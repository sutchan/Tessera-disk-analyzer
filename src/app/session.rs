use super::*;

use std::time::Instant;

use tessera::format::human_size;

use crate::ui::text::shorten;

impl App {
    pub(crate) fn save_snapshot(&mut self) {
        if self.tree_is_preview {
            return;
        }
        if self.tree.as_ref().is_some_and(|tree| tree.cancelled) {
            return;
        }
        // Cloning the `Arc` hands the worker a shared handle in O(1); deep
        // copying the tree here would stall the UI thread for every node and
        // double peak memory right after a large scan.
        let Some(tree) = self.tree.clone() else {
            return;
        };
        let path = tessera::cache::default_path();
        // A previous writer must finish before another one starts: dropping its
        // JoinHandle would hide write errors and two threads would race on the
        // same snapshot path.
        if let Some(handle) = self.pending_snapshot.take() {
            self.finish_snapshot(handle);
        }
        // Serialize on a worker: a large tree can take long enough to write
        // that doing it inline after a scan would stall the UI thread.
        self.pending_snapshot = Some(std::thread::spawn(move || {
            tessera::cache::save(&tree, &path)
        }));
    }

    /// Collects the background snapshot result without blocking the UI.
    pub(crate) fn poll_snapshot(&mut self) {
        let Some(handle) = self.pending_snapshot.take() else {
            return;
        };
        if !handle.is_finished() {
            self.pending_snapshot = Some(handle);
            return;
        }
        self.finish_snapshot(handle);
    }

    fn finish_snapshot(&mut self, handle: std::thread::JoinHandle<std::io::Result<u64>>) {
        match handle.join() {
            Ok(Ok(_)) => self.snapshot_available = true,
            Ok(Err(err)) => {
                // Localized like every other status message: the GUI ships a
                // full Chinese mode, so an English-only failure string leaks the
                // untranslated path.
                let message = match self.lang {
                    tessera::i18n::Lang::En => {
                        format!("Could not save the scan snapshot: {err}")
                    }
                    tessera::i18n::Lang::ZhCn => format!("无法保存扫描快照：{err}"),
                };
                self.set_status(message);
            }
            Err(_) => {
                let message = self.lang.t(
                    "The snapshot writer stopped unexpectedly.",
                    "快照写入线程意外中止。",
                );
                self.set_status(message);
            }
        }
    }

    fn stop_current_scan(&mut self) {
        if let Some(scanner) = self.scanner.take() {
            scanner.cancel();
        }
        if self.tree_is_preview {
            // A cancelled preview must never be cached or mistaken for a
            // completed scan.
            self.tree = None;
        }
        self.tree_is_preview = false;
        self.progress = tessera::scanner::Progress::default();
    }

    /// Opens a tree kept in memory from an earlier scan in this session.
    pub fn open_cached(&mut self, index: usize) {
        if index >= self.cache.len() {
            return;
        }
        self.stop_current_scan();
        let (path, tree) = self.cache.remove(index);
        let same_path = self
            .tree
            .as_ref()
            .map(|current| current.root_path == path)
            .unwrap_or(false);
        if same_path {
            self.tree = None;
        }
        self.remember_current();
        let size = tree.total_size();
        self.install_tree(tree);
        self.path_input = path.display().to_string();
        let message = match self.lang {
            tessera::i18n::Lang::En => format!(
                "Opened cached scan of {} ({})",
                shorten(&path.display().to_string(), 58),
                human_size(size)
            ),
            tessera::i18n::Lang::ZhCn => format!(
                "已打开缓存的扫描：{}（{}）",
                shorten(&path.display().to_string(), 58),
                human_size(size)
            ),
        };
        self.status = Some((message, Instant::now()));
    }

    /// Loads the snapshot written by the last successful scan. It can be stale,
    /// so the status line says so and Rescan is always available.
    pub fn restore_snapshot(&mut self) {
        self.stop_current_scan();
        let path = tessera::cache::default_path();
        match tessera::cache::load(&path) {
            Ok(tree) => {
                let root = tree.root_path.clone();
                self.remember_current();
                self.install_tree(std::sync::Arc::new(tree));
                self.path_input = root.display().to_string();
                let message = match self.lang {
                    tessera::i18n::Lang::En => format!(
                        "Restored snapshot of {} — rescan for fresh figures",
                        shorten(&root.display().to_string(), 52)
                    ),
                    tessera::i18n::Lang::ZhCn => format!(
                        "已恢复 {} 的快照 — 重新扫描可获取最新数据",
                        shorten(&root.display().to_string(), 52)
                    ),
                };
                self.status = Some((message, Instant::now()));
            }
            Err(err) => {
                self.snapshot_available = false;
                let message = match self.lang {
                    tessera::i18n::Lang::En => {
                        format!("Could not read the saved scan: {err}")
                    }
                    tessera::i18n::Lang::ZhCn => {
                        format!("无法读取已保存的扫描：{err}")
                    }
                };
                self.status = Some((message, Instant::now()));
            }
        }
    }
}
