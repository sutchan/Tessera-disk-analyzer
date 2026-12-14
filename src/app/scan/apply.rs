//! Installing completed scans and keeping the session cache coherent.

use std::time::Instant;

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;
use tessera::model::Tree;
use tessera::scanner::ScanResult;

use crate::app::View;
use crate::ui::text::shorten;

use super::App;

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
            self.status = Some((message, Instant::now()));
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
        self.install_tree(tree);
        let scanned = self.tree.as_ref().expect("just installed");
        let elapsed = scanned.elapsed_ms;
        let size = scanned.total_size();
        let files = scanned.total_files();

        let snapshot_error = if cancelled {
            None
        } else {
            self.save_snapshot().err()
        };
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
        }
        if let Some(err) = snapshot_error {
            let suffix = match self.lang {
                Lang::En => format!(" · snapshot not saved: {err}"),
                Lang::ZhCn => format!(" · 快照未保存：{err}"),
            };
            message.push_str(&suffix);
        }
        self.status = Some((message, Instant::now()));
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

    pub(crate) fn install_tree(&mut self, tree: Tree) {
        // A complete tree is a content change, so both versions advance.
        self.generation = self.generation.saturating_add(1);
        self.tree_version = self.tree_version.saturating_add(1);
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
