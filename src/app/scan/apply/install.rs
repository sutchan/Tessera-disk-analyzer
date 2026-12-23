//! Installing an authoritative (complete) tree and reanchoring views.

use std::sync::Arc;

use tessera::model::Tree;

use crate::app::View;

use super::super::App;

impl App {
    pub(crate) fn install_tree(&mut self, tree: Arc<Tree>) {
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
