//! Live scan polling and fresh shallow trees for the UI.

use std::time::{Duration, Instant};

use eframe::egui;

use tessera::model::{NodeId, Tree};

use crate::app::View;

use super::App;

#[cfg(test)]
mod tests;

fn remap_node(old: &Tree, new: &Tree, id: NodeId) -> Option<NodeId> {
    if (id as usize) >= old.nodes.len() {
        return None;
    }
    new.find_path(&old.path_of(id))
}

/// 树换入后重新定位各视图的交互状态（focus / selected / hovered / history）。
///
/// `stable` 表示「当前树是 preview 且 root 未变」。预览节点 ID 来自
/// append-only arena 的位置索引（`scanner/preview.rs` 的 `ids[index] =
/// out.len()`）：父节点总是先于子节点 append，root 由 `ids[root_index]` 恒定
/// 解析为 0。因此同一 root 的相邻两次 preview 之间，既有 NodeId 仍指向同一
/// 逻辑节点，路径 remap 完全不必要——只需一次边界检查（ID 是否仍落在新
/// `nodes` 范围内），即可省掉每视图 4 类 `find_path` 路径查找。
///
/// `stable == false`（完成扫描→预览、或由非 preview 树换入）时节点布局不同，
/// 沿用原有路径 remap，绝不假设 ID 稳定。
fn reanchor_views(old: &Tree, new: &Tree, views: &mut [View], stable: bool) {
    let root = new.root;
    if stable {
        // 【稳定分支】append-only arena → ID 稳定；只做边界检查，不查路径。
        for view in views {
            if !new.contains(view.focus) {
                view.focus = root;
            }
            view.selected = view.selected.filter(|id| new.contains(*id));
            view.hovered = view.hovered.filter(|id| new.contains(*id));
            view.history.retain(|id| new.contains(*id));
        }
        return;
    }
    // 【非稳定分支】节点布局不可假设，保留原有逐视图路径 remap。
    for view in views {
        let focus = remap_node(old, new, view.focus).unwrap_or(root);
        let history = std::mem::take(&mut view.history)
            .into_iter()
            .filter_map(|id| remap_node(old, new, id))
            .collect();
        view.focus = focus;
        view.history = history;
        view.selected = view.selected.and_then(|id| remap_node(old, new, id));
        view.hovered = view.hovered.and_then(|id| remap_node(old, new, id));
    }
}

impl App {
    pub(crate) fn poll_scanner(&mut self, ctx: &egui::Context) {
        let Some(scanner) = &self.scanner else {
            return;
        };
        if !scanner.is_finished() {
            self.progress = scanner.snapshot();
            // Show the first shallow tree as soon as the root exists, then
            // refresh it on a steady cadence while the worker keeps walking.
            if self.tree.is_none() || self.last_preview.elapsed() >= Duration::from_millis(260) {
                if let Some(tree) = scanner.preview() {
                    self.install_preview(tree);
                }
                self.last_preview = Instant::now();
            }
            let delay = if self.tree.is_none() { 16 } else { 120 };
            ctx.request_repaint_after(Duration::from_millis(delay));
            return;
        }
        let scanner = self.scanner.take().expect("checked above");
        if let Some(result) = scanner.take_result() {
            self.apply_result(result);
        } else {
            // The worker vanished without publishing a result (for example a
            // panic outside the catch_unwind guard). Never leave a stale
            // preview pinned on screen with no way to finish.
            self.tree = None;
            self.tree_is_preview = false;
            self.progress = tessera::scanner::Progress::default();
            self.tag_hits.clear();
            self.tag_dirty = false;
            self.top_files.clear();
            self.clear_completion();
            let message = self.lang.t(
                "The scan stopped without producing a result.",
                "扫描已停止，但没有生成结果。",
            );
            self.set_error(message);
        }
        ctx.request_repaint();
    }

    pub(crate) fn install_preview(&mut self, tree: Tree) {
        let root = tree.root;
        let same_root = self
            .tree
            .as_ref()
            .map(|current| current.root_path == tree.root_path)
            .unwrap_or(false);
        // 内容指纹（O(1)）：连续两次预览内容完全相同时，`content_version`
        // 与 `top_files` 都不必重算；`generation` 仍每次递增（见下）。
        let fingerprint = crate::app::core::content_fingerprint(&tree);
        // 换 root 一律视为内容变化——指纹不含路径，两个不同 root 的浅层树
        // 可能三项数值恰好相同，但布局必须失效，否则会画出上一棵树的瓦片。
        let content_changed = !same_root || self.content_fingerprint != Some(fingerprint);
        if !same_root {
            let depth = self.settings.default_depth;
            self.views = (0..self.layout.count())
                .map(|_| View::new_with_depth(root, depth))
                .collect();
            self.active = 0;
        } else {
            let old = self.tree.as_ref().expect("same_root checked above");
            // preview→preview 且 root 未变 → NodeId 稳定，跳过 remap；
            // 完成扫描→预览（tree_is_preview == false）仍走路径 remap。
            let stable = self.tree_is_preview;
            reanchor_views(old, &tree, &mut self.views, stable);
        }
        // `generation` 是帧/预览世代：每次预览刷新仍递增，交互逻辑与既有测试
        // 依赖这一点；它不再驱动 treemap 布局键（改由 `content_version` 驱动）。
        self.generation += 1;
        if content_changed {
            self.content_version = self.content_version.saturating_add(1);
            // `tree_version` 给整树派生缓存（过滤权重、侧栏统计、详情列表）
            // 当失效键：预览内容真的变了就必须重算，否则过滤权重会一直停在
            // 第一帧预览（新节点的权重读到 0 而被过滤隐藏）；内容指纹没变
            // 的预览刷新仍不会触发 O(N) 遍历。
            self.tree_version = self.tree_version.saturating_add(1);
            self.content_fingerprint = Some(fingerprint);
            // `top_files` 只取决于内容（O(N) + 堆），内容没变就沿用上次结果。
            // 存的是 NodeId，名称在绘制时按当前树读取，因此改名无需重算。
            self.top_files = tree.largest_files(18);
        }
        self.tree = Some(std::sync::Arc::new(tree));
        self.tree_is_preview = true;
        // 预览每 260 ms 刷新一次，而 `TagSet::hits` 是 O(N×T)：这里只置脏标记，
        // 由 `flush_preview_tags` 按 500 ms 窗口最多重算一次；扫描结束时
        // `install_tree` 会同步补一次最终重算，不会漏。
        self.mark_tags_dirty();
    }
}
