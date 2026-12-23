use super::*;

use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;

use tessera::scanner::{Progress, ScanOptions, Scanner};

mod apply;
mod live;

impl App {
    // ----- scanning -----------------------------------------------------

    pub fn start_scan(&mut self, ctx: &egui::Context, path: PathBuf) {
        let path = if path.is_absolute() {
            path
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(&path))
                .unwrap_or(path)
        };
        if !path.exists() {
            let message = self.lang.t("That path does not exist.", "该路径不存在。");
            self.set_error(format!("{message} {}", path.display()));
            return;
        }
        let previous_scanner = self.scanner.take();

        let mut options = ScanOptions::new(path.clone());
        options.streams = self.settings.streams;
        options.skip_hidden = self.settings.skip_hidden;
        options.threads = (self.settings.threads > 0).then_some(self.settings.threads);
        match Scanner::start(options) {
            Ok(scanner) => {
                // Cancel the previous worker only after the new one has
                // started: a failed start must leave the old scan intact.
                if let Some(previous) = previous_scanner {
                    previous.cancel();
                }
                self.path_input = path.display().to_string();
                self.remember_current();
                self.tree = None;
                self.tree_is_preview = true;
                self.top_files.clear();
                self.tag_hits.clear();
                self.tag_dirty = false;
                // 新扫描的第一帧预览就重算标签，不必等满一个防抖窗口。
                self.last_tag_recompute = Instant::now() - super::tag_actions::TAG_DEBOUNCE;
                self.last_preview = Instant::now();
                self.scanner = Some(scanner);
                self.progress = Progress::default();
                // 新扫描开始：旧的完成态徽标描述的是上一棵树，必须立刻清掉。
                self.clear_completion();
                let message = self.lang.t("Scanning", "正在扫描");
                self.set_status(format!("{message} {}", path.display()));
                ctx.request_repaint();
            }
            Err(err) => {
                // Keep the previous scanner running so its preview/result is
                // still reachable; only the new request failed.
                self.scanner = previous_scanner;
                let message = self.lang.t("Cannot scan", "无法扫描");
                self.set_error(format!("{message} {}: {err}", path.display()));
            }
        }
    }

    pub fn request_scan(&mut self, path: PathBuf) {
        self.pending_scan = Some(path);
    }

    pub fn stop_scan(&mut self) {
        if let Some(scanner) = &self.scanner {
            scanner.cancel();
            self.set_status(self.lang.t("Stopping scan…", "正在停止扫描…"));
        }
    }

    pub fn rescan(&mut self) {
        let path = self
            .tree
            .as_ref()
            .map(|tree| tree.root_path.clone())
            .unwrap_or_else(|| PathBuf::from(self.path_input.trim()));
        self.request_scan(path);
    }
}
