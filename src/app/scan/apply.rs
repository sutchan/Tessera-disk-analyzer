//! Installing completed scans and keeping the session cache coherent.

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;
use tessera::scanner::ScanResult;

use crate::ui::text::shorten;

use super::App;

mod badge;
mod install;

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
            self.tag_dirty = false;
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
        if let Some(badge) =
            badge::completion_badge(elapsed, size, files, &self.path_input, cancelled)
        {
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
}
