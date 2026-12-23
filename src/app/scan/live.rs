//! Live scan polling and fresh shallow trees for the UI.

use std::time::{Duration, Instant};

use eframe::egui;

use tessera::model::Tree;

use crate::app::View;

use super::App;

fn remap_node(
    old: &Tree,
    new: &Tree,
    id: tessera::model::NodeId,
) -> Option<tessera::model::NodeId> {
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
            // Only a genuinely different scan root is a content-version
            // change; periodic preview refreshes must not invalidate the
            // expensive whole-tree derived caches.
            self.tree_version = self.tree_version.saturating_add(1);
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use tessera::model::{Node, NodeId};

    use crate::app::test_support::{sample_tree, tag_set, test_app};

    #[test]
    fn preview_to_preview_same_root_keeps_focus_and_selection() {
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tree_is_preview = true;
        {
            let view = &mut app.views[0];
            view.focus = 1;
            view.selected = Some(3);
            view.hovered = Some(2);
            view.history = vec![0, 1, 2];
        }

        // 下一次 preview：append-only arena 只追加节点，前 4 个 ID 保持不变。
        let mut next = sample_tree("/tmp/root");
        let extra = next.nodes.len() as NodeId;
        next.nodes.push(Node::dir("new", Some(1), 2));
        next.nodes[1].children.push(extra);
        next.finalize();
        app.install_preview(next);

        assert_eq!(app.views[0].focus, 1);
        assert_eq!(app.views[0].selected, Some(3));
        assert_eq!(app.views[0].hovered, Some(2));
        assert_eq!(app.views[0].history, vec![0, 1, 2]);
        // generation 语义本轮不变：预览刷新仍递增。
        assert_eq!(app.generation, 1);
    }

    #[test]
    fn stable_preview_skips_path_remap_even_if_names_change() {
        // 旧树选中的是 id=2 ("a.txt")；新树同位置改名。稳定分支应保留 ID，
        // 若错误走了 remap 则会因 find_path 找不到旧路径而清空选中。
        let mut app = test_app();
        let old = sample_tree("/tmp/root");
        app.tree = Some(Arc::new(old.clone()));
        app.tree_is_preview = true;
        app.views[0].focus = 2;
        app.views[0].selected = Some(2);
        app.views[0].hovered = Some(2);
        app.views[0].history = vec![2];

        let mut next = old;
        next.nodes[2].name = "renamed.txt".into();
        app.install_preview(next);

        assert_eq!(app.views[0].focus, 2);
        assert_eq!(app.views[0].selected, Some(2));
        assert_eq!(app.views[0].hovered, Some(2));
        assert_eq!(app.views[0].history, vec![2]);
    }

    #[test]
    fn completed_to_preview_still_remaps_by_path() {
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        // 完成扫描后的完整树：tree_is_preview == false，必须走路径 remap。
        app.tree_is_preview = false;
        app.views[0].focus = 3; // "b.txt"
        app.views[0].selected = Some(2); // "a.txt"
        app.views[0].history = vec![1, 3];

        let mut next = sample_tree("/tmp/root");
        // 节点顺序互换但 children 不变 → find_path 按名称解析，ID 随之互换。
        next.nodes.swap(2, 3);
        app.install_preview(next);

        assert_eq!(app.views[0].focus, 2);
        assert_eq!(app.views[0].selected, Some(3));
        assert_eq!(app.views[0].history, vec![1, 2]);
        assert_eq!(app.views[0].hovered, None);
    }

    #[test]
    fn root_change_rebuilds_views() {
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tree_is_preview = true;
        app.views[0].focus = 3;
        app.views[0].selected = Some(2);
        app.views[0].history = vec![1, 3];

        app.install_preview(sample_tree("/tmp/other"));

        assert_eq!(app.views[0].focus, 0);
        assert_eq!(app.views[0].selected, None);
        assert_eq!(app.views[0].hovered, None);
        assert!(app.views[0].history.is_empty());
        assert_eq!(app.active, 0);
    }

    #[test]
    fn stable_branch_drops_out_of_range_ids() {
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tree_is_preview = true;
        let ghost: NodeId = 99;
        app.views[0].focus = ghost;
        app.views[0].selected = Some(ghost);
        app.views[0].hovered = Some(ghost);
        app.views[0].history = vec![1, ghost, 2];

        app.install_preview(sample_tree("/tmp/root"));

        assert_eq!(app.views[0].focus, 0);
        assert_eq!(app.views[0].selected, None);
        assert_eq!(app.views[0].hovered, None);
        assert_eq!(app.views[0].history, vec![1, 2]);
    }

    #[test]
    fn install_preview_defers_tag_recompute_to_the_debounce_window() {
        // 连续 260 ms 预览刷新不该每次都跑 O(N×T) 的 hits：窗口内只置脏。
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tree_is_preview = true;
        app.tags = tag_set();
        let now = Instant::now();
        app.last_tag_recompute = now;

        app.install_preview(sample_tree("/tmp/root"));

        assert!(app.tag_dirty, "预览换树必须置脏");
        assert!(
            app.tag_hits.is_empty(),
            "窗口内不应有全量重算，旧的命中掩码保持不变"
        );
        // 260 ms 后的下一次预览仍在窗口内 → 仍然跳过。
        assert!(!app.flush_preview_tags(now + Duration::from_millis(260)));
        assert!(app.tag_dirty);
    }

    #[test]
    fn flush_preview_tags_recomputes_once_per_window() {
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tree_is_preview = true;
        app.tags = tag_set();
        let now = Instant::now();
        app.last_tag_recompute = now;
        app.install_preview(sample_tree("/tmp/root"));

        // 窗口到点：重算一次，命中 a.txt(id=2) 并冒泡到 docs 与 root。
        assert!(app.flush_preview_tags(now + Duration::from_millis(500)));
        assert!(!app.tag_dirty);
        assert_eq!(app.tag_hits.get(2).copied(), Some(1));
        assert_eq!(app.tag_hits.get(1).copied(), Some(1));
        assert_eq!(app.tag_hits.get(0).copied(), Some(1));

        // 没有新的脏标记时不重复重算。
        assert!(!app.flush_preview_tags(now + Duration::from_millis(1400)));

        // 再次换预览树 → 进入下一个窗口：从上次重算（t+500）起再等 500 ms。
        app.install_preview(sample_tree("/tmp/root"));
        assert!(app.tag_dirty);
        assert!(!app.flush_preview_tags(now + Duration::from_millis(600)));
        assert!(!app.flush_preview_tags(now + Duration::from_millis(999)));
        assert!(app.flush_preview_tags(now + Duration::from_millis(1000)));
        assert!(!app.tag_dirty);
    }

    #[test]
    fn install_tree_always_flushes_the_pending_tag_recompute() {
        // 扫描结束：预览期留下的脏标记必须在安装完整结果时落地，不能漏。
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tree_is_preview = true;
        app.tags = tag_set();
        app.last_tag_recompute = Instant::now();
        app.install_preview(sample_tree("/tmp/root"));
        assert!(app.tag_dirty);
        assert!(app.tag_hits.is_empty());

        app.install_tree(Arc::new(sample_tree("/tmp/root")));

        assert!(!app.tag_dirty, "完整结果安装后不得残留脏标记");
        assert_eq!(app.tag_hits.get(2).copied(), Some(1));
    }

    #[test]
    fn manual_tag_edit_stays_immediate_inside_the_window() {
        // 手动编辑路径不走 debounce：窗口内（刚刚重算过）也必须即时生效。
        let mut app = test_app();
        app.tree = Some(Arc::new(sample_tree("/tmp/root")));
        app.tags = tag_set();
        app.last_tag_recompute = Instant::now();

        app.recompute_tags();

        assert!(!app.tag_dirty);
        assert_eq!(app.tag_hits.get(2).copied(), Some(1));
    }

    // ----- 内容版本 / generation 分离 ----------------------------------

    /// 用当前 `content_version` 拼一个代表性 `LayoutKey`，area/filter 固定。
    fn layout_key(app: &crate::app::App) -> crate::app::LayoutKey {
        let view = &app.views[0];
        crate::app::LayoutKey {
            content_version: app.content_version,
            focus: view.focus,
            depth_limit: view.depth_limit,
            area: (0, 0, 100, 100),
            filter: view.filter_text.clone(),
        }
    }

    #[test]
    fn content_fingerprint_is_nodes_total_size_and_root_children() {
        // sample_tree: 4 个节点、总字节 300、root 只有 docs 一个直接子项。
        let tree = sample_tree("/tmp/root");
        assert_eq!(crate::app::core::content_fingerprint(&tree), (4, 300, 1));
    }

    #[test]
    fn identical_preview_keeps_content_version_and_layout_key() {
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        let content_version = app.content_version;
        let key = layout_key(&app);
        assert_eq!(content_version, 1, "首棵树安装是一次内容变化");
        assert_eq!(app.generation, 1);

        // 连续两次内容完全相同的预览：content_version 不变、布局键稳定，
        // 但帧世代 generation 仍递增。
        app.install_preview(sample_tree("/tmp/root"));

        assert_eq!(
            app.content_version, content_version,
            "内容没变就不该失效布局"
        );
        assert_eq!(layout_key(&app), key, "LayoutKey 必须稳定，才能复用瓦片");
        assert_eq!(app.generation, 2, "generation 仍每次预览递增");
    }

    #[test]
    fn preview_content_changes_advance_content_version() {
        // 节点数 +1（追加一个空目录；总字节与 root 子项数不变）。
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        let before = app.content_version;
        let mut more_nodes = sample_tree("/tmp/root");
        let extra = more_nodes.nodes.len() as NodeId;
        more_nodes.nodes.push(Node::dir("new", Some(1), 2));
        more_nodes.nodes[1].children.push(extra);
        more_nodes.finalize();
        app.install_preview(more_nodes);
        assert_eq!(app.content_version, before + 1, "节点数变化必须失效布局");

        // total_size 变化（文件大小 100 → 150）。
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        let before = app.content_version;
        let mut heavier = sample_tree("/tmp/root");
        heavier.nodes[2].own_size = 150;
        heavier.nodes[2].size = 150;
        heavier.finalize();
        assert_eq!(crate::app::core::content_fingerprint(&heavier), (4, 350, 1));
        app.install_preview(heavier);
        assert_eq!(app.content_version, before + 1, "总字节变化必须失效布局");

        // root 直接子项数变化（把 b.txt 从 docs 提到 root；节点数与总字节不变）。
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        let before = app.content_version;
        let mut reparented = sample_tree("/tmp/root");
        reparented.nodes[1].children = vec![2];
        reparented.nodes[0].children = vec![1, 3];
        reparented.finalize();
        assert_eq!(
            crate::app::core::content_fingerprint(&reparented),
            (4, 300, 2)
        );
        app.install_preview(reparented);
        assert_eq!(
            app.content_version,
            before + 1,
            "root 子项数变化必须失效布局"
        );
    }

    #[test]
    fn root_change_always_advances_content_version() {
        // 另一个 root 的浅层树三项指纹可能完全相同，但内容版本必须递增，
        // 否则会用上一棵树的瓦片。
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        let before = app.content_version;
        app.install_preview(sample_tree("/tmp/other"));
        assert_eq!(app.content_version, before + 1);
    }

    #[test]
    fn install_tree_always_advances_content_version() {
        // 完整树即使指纹与最后一次预览相同，也强制失效一次布局。
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        let before = app.content_version;
        let generation = app.generation;
        app.install_tree(Arc::new(sample_tree("/tmp/root")));
        assert_eq!(app.content_version, before + 1);
        assert_eq!(app.generation, generation + 1);
        assert_eq!(
            app.content_fingerprint,
            Some((4, 300, 1)),
            "完整树安装要记录指纹，供后续预览比较"
        );
    }

    #[test]
    fn unchanged_preview_skips_largest_files_recompute() {
        let mut app = test_app();
        app.install_preview(sample_tree("/tmp/root"));
        assert!(!app.top_files.is_empty());

        // 指纹没变时沿用已有 top_files（用哨兵值验证确实没重算）。
        app.top_files = vec![99];
        app.install_preview(sample_tree("/tmp/root"));
        assert_eq!(
            app.top_files,
            vec![99],
            "内容相同时应跳过 O(N) 的 largest_files"
        );

        // 内容变化时必须重算。
        let mut heavier = sample_tree("/tmp/root");
        heavier.nodes[2].own_size = 150;
        heavier.nodes[2].size = 150;
        heavier.finalize();
        app.install_preview(heavier);
        assert_ne!(app.top_files, vec![99]);
        assert!(!app.top_files.is_empty());
    }
}
