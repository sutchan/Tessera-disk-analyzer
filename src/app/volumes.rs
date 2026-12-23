//! Disk-volume helpers for the toolbar switch chip.

use std::path::{Path, PathBuf};

use tessera::i18n::Lang;

use super::{App, DiskInfo};

impl App {
    /// Index of the disk that contains the current tree (or typed path).
    pub fn current_volume_index(&self) -> Option<usize> {
        let path = self
            .tree
            .as_ref()
            .map(|tree| tree.root_path.clone())
            .or_else(|| {
                let typed = self.path_input.trim();
                (!typed.is_empty()).then(|| PathBuf::from(typed))
            })?;
        self.volume_index_for_path(&path)
    }

    /// Index of the disk that owns `path`, preferring the most specific mount.
    pub(crate) fn volume_index_for_path(&self, path: &Path) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for (index, disk) in self.disks.iter().enumerate() {
            if path_belongs_to(path, &disk.mount) {
                let len = disk.mount.to_string_lossy().len();
                if best.map(|(_, current)| len > current).unwrap_or(true) {
                    best = Some((index, len));
                }
            }
        }
        best.map(|(index, _)| index)
    }

    /// The volume the UI treats as "selected".
    ///
    /// Priority: an explicit single-click selection (`selected_volume`) wins;
    /// otherwise fall back to the derived `current_volume_index()` (the volume
    /// of the installed tree or typed path). The current volume's `●` marker
    /// always comes from `current_volume_index()`, never from this value.
    pub fn effective_volume_index(&self) -> Option<usize> {
        resolve_volume_index(self.selected_volume, self.current_volume_index())
    }

    /// Short label for the chip, e.g. `C:` or `/home`.
    pub fn current_volume_label(&self) -> String {
        self.effective_volume_index()
            .and_then(|index| self.disks.get(index))
            .map(DiskInfo::mount_label)
            .unwrap_or_else(|| match self.lang {
                Lang::En => "Volumes".to_string(),
                Lang::ZhCn => "磁盘".to_string(),
            })
    }

    /// Single click on a volume row or popup item: record the candidate, no
    /// scan is started.
    pub fn select_volume(&mut self, index: usize) {
        if index < self.disks.len() {
            self.selected_volume = Some(index);
        }
    }

    /// Scan the explicitly selected volume, or fall back to the derived one.
    /// Shared by the popup button and any future keyboard shortcut.
    pub fn scan_selected_volume(&mut self) {
        match self.effective_volume_index() {
            Some(index) if index < self.disks.len() => self.scan_volume(index),
            _ => self.cycle_volume(),
        }
    }

    /// Double-click behavior: move to the next mounted volume and scan it.
    pub fn cycle_volume(&mut self) {
        if self.disks.is_empty() {
            self.disks = DiskInfo::list();
        }
        if self.disks.is_empty() {
            let message = self.lang.t("No disk volumes found.", "没有找到磁盘卷。");
            self.set_error(message);
            return;
        }
        let next = self
            .effective_volume_index()
            .map(|index| (index + 1) % self.disks.len())
            .unwrap_or(0);
        self.scan_volume(next);
    }

    /// Select a volume and request a scan (double-click, popup button, cycle).
    pub fn scan_volume(&mut self, index: usize) {
        let Some(disk) = self.disks.get(index).cloned() else {
            return;
        };
        self.selected_volume = Some(index);
        self.volume_menu_open = false;
        self.request_scan(disk.mount.clone());
        let message = match self.lang {
            Lang::En => format!("Scanning volume {}", disk.mount_label()),
            Lang::ZhCn => format!("正在扫描磁盘 {}", disk.mount_label()),
        };
        self.set_status(message);
    }

    pub fn refresh_disks(&mut self) {
        self.disks = DiskInfo::list();
        if self
            .selected_volume
            .is_some_and(|index| index >= self.disks.len())
        {
            self.selected_volume = None;
        }
    }
}

/// Explicit selection wins over the derived current volume.
pub(crate) fn resolve_volume_index(
    selected: Option<usize>,
    current: Option<usize>,
) -> Option<usize> {
    selected.or(current)
}

fn path_belongs_to(path: &Path, mount: &Path) -> bool {
    let normalize = |value: &Path| {
        value
            .to_string_lossy()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_ascii_lowercase()
    };
    let path = normalize(path);
    let mount = normalize(mount);
    if mount.is_empty() {
        return path.starts_with('/');
    }
    path == mount || path.starts_with(&format!("{mount}/"))
}

#[cfg(test)]
mod tests {
    use super::{path_belongs_to, resolve_volume_index};
    use std::path::Path;

    #[test]
    fn explicit_selection_wins_over_derived_volume() {
        assert_eq!(resolve_volume_index(Some(2), Some(0)), Some(2));
        assert_eq!(resolve_volume_index(None, Some(0)), Some(0));
        assert_eq!(resolve_volume_index(Some(1), None), Some(1));
        assert_eq!(resolve_volume_index(None, None), None);
    }

    #[test]
    fn windows_mounts_match_case_insensitively() {
        assert!(path_belongs_to(
            Path::new(r"c:\Users\Admin"),
            Path::new("C:\\")
        ));
        assert!(path_belongs_to(Path::new(r"C:\"), Path::new(r"C:\")));
        assert!(!path_belongs_to(Path::new(r"D:\Data"), Path::new(r"C:\")));
    }

    #[test]
    fn unix_root_and_nested_mounts_match() {
        assert!(path_belongs_to(Path::new("/home/user"), Path::new("/")));
        assert!(path_belongs_to(Path::new("/home/user"), Path::new("/home")));
        assert!(!path_belongs_to(
            Path::new("/home/user"),
            Path::new("/home2")
        ));
    }
}
