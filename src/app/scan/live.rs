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
            let message = self.lang.t(
                "The scan stopped without producing a result.",
                "扫描已停止，但没有生成结果。",
            );
            self.status = Some((message.to_string(), Instant::now()));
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
            for view in &mut self.views {
                let focus = remap_node(old, &tree, view.focus).unwrap_or(root);
                let history = std::mem::take(&mut view.history)
                    .into_iter()
                    .filter_map(|id| remap_node(old, &tree, id))
                    .collect();
                view.focus = focus;
                view.history = history;
                view.selected = view.selected.and_then(|id| remap_node(old, &tree, id));
                view.hovered = view.hovered.and_then(|id| remap_node(old, &tree, id));
            }
        }
        self.generation += 1;
        self.top_files = tree.largest_files(18);
        self.tree = Some(std::sync::Arc::new(tree));
        self.tree_is_preview = true;
        self.recompute_tags();
    }
}
