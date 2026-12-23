//! Installing completed scans and keeping the session cache coherent.

use std::time::Instant;

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;
use tessera::model::Tree;
use tessera::scanner::ScanResult;

use crate::app::{CompletionBadge, View};
use crate::ui::text::shorten;

use super::App;

/// 完成态徽标的唯一写入条件：真实扫描成功且未被取消。
///
/// 取消只产生部分结果（`tree.cancelled`），必须走 Info 消息而不是成功徽标，
/// 否则用户会把不完整的数字当成最终答案。
fn completion_badge(
    elapsed_ms: u64,
    size: u64,
    files: u64,
    root: &str,
    cancelled: bool,
) -> Option<CompletionBadge> {
    if cancelled {
        return None;
    }
    Some(CompletionBadge {
        elapsed_ms,
        size,
        files,
        root: shorten(root, 60),
        at: Instant::now(),
    })
}

impl App {
    pub(crate) fn apply_result(&mut self, result: ScanResult) {
        let tree = result.tree;
        let cancelled = tree.cancelled;
        let root_is_dir = tree.node(tree.root).is_dir();
        let empty_but_valid = root_is_dir
            && tree.nodes.len() == 1
            && tree.total_size() == 0
            && result.errors.is_empty();
        // A cancelled scan still has a meaningful root node: keep it so the
        // window can show "stopped early" instead of an empty placeholder.
        let usable = tree.nodes.len() > 1
            || !root_is_dir
            || tree.total_size() > 0
            || empty_but_valid
            || cancelled;
        if !usable {
            let message = result.errors.first().cloned().unwrap_or_else(|| {
                self.lang
                    .t(
                        "Nothing could be read at that path.",
                        "该路径下没有可读取的内容。",
                    )
                    .to_string()
            });
            self.tree = None;
            self.tree_is_preview = false;
            self.top_files.clear();
            self.tag_hits.clear();
            self.clear_completion();
            self.set_error(message);
            return;
        }

        let same_root_current = self
            .tree
            .as_ref()
            .map(|current| current.root_path == tree.root_path)
            .unwrap_or(false);
        if !same_root_current {
            self.remember_current();
        }
        self.install_tree(std::sync::Arc::new(tree));
        let scanned = self.tree.as_ref().expect("just installed");
        let elapsed = scanned.elapsed_ms;
        let size = scanned.total_size();
        let files = scanned.total_files();

        if !cancelled {
            self.save_snapshot();
        }
        let mut message = match self.lang {
            Lang::En => format!(
                "Scanned {} — {} in {} files ({})",
                shorten(&self.path_input, 60),
                human_size(size),
                human_count(files),
                human_duration(elapsed)
            ),
            Lang::ZhCn => format!(
                "扫描完成 {} — {}，{} 个文件（{}）",
                shorten(&self.path_input, 60),
                human_size(size),
                human_count(files),
                human_duration(elapsed)
            ),
        };
        if cancelled {
            message.push_str(self.lang.t(
                " · stopped early, figures are partial",
                " · 已提前停止，数据不完整",
            ));
            // 取消不是完成态：不写成功徽标，否则用户会以为数据是完整的。
            self.clear_completion();
            self.set_status(message);
            return;
        }
        // 真实扫描成功：写入常驻完成态徽标（不随 8 s 变暗、不被 10 s 清理），
        // 同时给一条瞬时成功消息说明结果。
        if let Some(badge) = completion_badge(elapsed, size, files, &self.path_input, cancelled) {
            self.set_completion(badge);
        }
        self.set_success(message);
    }

    /// Keeps the current tree for instant switching, newest first, at most four.
    pub(crate) fn remember_current(&mut self) {
        if self.tree_is_preview {
            self.tree = None;
            return;
        }
        let Some(tree) = self.tree.take() else { return };
        if tree.cancelled {
            return;
        }
        self.cache.retain(|(path, _)| path != &tree.root_path);
        self.cache.insert(0, (tree.root_path.clone(), tree));
        self.cache.truncate(4);
    }

    pub(crate) fn install_tree(&mut self, tree: std::sync::Arc<Tree>) {
        // 完整树（扫描结果 / 打开缓存 / 恢复快照）一律视为权威内容替换：
        // 即使指纹碰巧与上一次预览相同，也强制失效一次布局（一次性成本），
        // 避免完成扫描后仍沿用浅层预览的瓦片。`generation` 是帧世代，
        // `tree_version` 继续给既有整树缓存用，`content_version` 给布局用。
        self.generation = self.generation.saturating_add(1);
        self.tree_version = self.tree_version.saturating_add(1);
        self.content_version = self.content_version.saturating_add(1);
        self.content_fingerprint = Some(crate::app::core::content_fingerprint(&tree));
        let root = tree.root;
        let default_depth = self.settings.default_depth;
        let previous = self.tree.take();
        let same_root = previous
            .as_ref()
            .map(|old| old.root_path == tree.root_path)
            .unwrap_or(false);
        if same_root {
            let old = previous.as_ref().expect("checked above");
            let active = self.active.min(self.views.len().saturating_sub(1));
            let mut views = Vec::with_capacity(self.views.len());
            for view in &self.views {
                let focus = if (view.focus as usize) < old.nodes.len() {
                    tree.find_path(&old.path_of(view.focus)).unwrap_or(root)
                } else {
                    root
                };
                let mut next = View::new_with_depth(focus, view.depth_limit);
                next.history = view
                    .history
                    .iter()
                    .filter_map(|id| {
                        ((*id as usize) < old.nodes.len())
                            .then(|| tree.find_path(&old.path_of(*id)))
                            .flatten()
                    })
                    .collect();
                next.selected = view
                    .selected
                    .filter(|id| (*id as usize) < old.nodes.len())
                    .and_then(|id| tree.find_path(&old.path_of(id)));
                next.hovered = None;
                next.filter_text = view.filter_text.clone();
                next.filter = view.filter.clone();
                next.filter_errors = view.filter_errors.clone();
                next.depth_limit = view.depth_limit;
                views.push(next);
            }
            self.views = views;
            self.active = active;
        } else {
            self.views = (0..self.layout.count())
                .map(|_| View::new_with_depth(root, default_depth))
                .collect();
            self.active = 0;
        }
        self.top_files = tree.largest_files(18);
        self.tree = Some(tree);
        self.tree_is_preview = false;
        self.recompute_tags();
    }
}

#[cfg(test)]
mod tests {
    use super::completion_badge;

    #[test]
    fn finished_scan_publishes_a_completion_badge() {
        let badge = completion_badge(12_300, 4096, 42, "C:/data", false).expect("完成态必须写入");
        assert_eq!(badge.elapsed_ms, 12_300);
        assert_eq!(badge.size, 4096);
        assert_eq!(badge.files, 42);
        assert_eq!(badge.root, "C:/data");
    }

    #[test]
    fn cancelled_scan_never_publishes_a_completion_badge() {
        // 取消只得到部分结果，绝不能挂上「扫描完成」徽标。
        assert!(completion_badge(1_000, 10, 1, "C:/data", true).is_none());
    }
}
