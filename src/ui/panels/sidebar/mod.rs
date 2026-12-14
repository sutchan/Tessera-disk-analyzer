//! Left-hand sidebar: volumes, the current scan summary, cached scans and tags.
//!
//! The panel closure only renders; every mutation is recorded in
//! [`SidebarActions`] and applied after the panel closes, so painting never
//! borrows the app mutably.

use eframe::egui;

use tessera::tags::Tag;

use crate::app::{App, DiskInfo};
use crate::ui::theme::Palette;

mod cache;
mod scan_summary;
mod tags;
mod volumes;

pub(super) struct SidebarData {
    pub lang: tessera::i18n::Lang,
    pub palette: Palette,
    pub disks: Vec<DiskInfo>,
    pub current_volume: Option<usize>,
    pub tags: Vec<Tag>,
    pub tags_full: bool,
    pub cached: Vec<(usize, String, u64)>,
    pub snapshot_available: bool,
    pub summary: Option<ScanSummary>,
}

pub(super) struct ScanSummary {
    pub root: String,
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub elapsed_ms: u64,
    pub errors: u64,
    pub links: u64,
    pub cancelled: bool,
    pub preview: bool,
    pub totals: [u64; 9],
    pub ads: u32,
    pub ads_bytes: u64,
}

#[derive(Default)]
pub(super) struct SidebarActions {
    pub refresh: bool,
    pub scan_request: Option<std::path::PathBuf>,
    pub remove_tag: Option<usize>,
    pub add_tag: bool,
    pub open_cache: Option<usize>,
    pub restore_snapshot: bool,
}

pub fn sidebar(app: &mut App, ui: &mut egui::Ui) {
    // 侧栏统计只随树内容变化，按 tree_version 缓存：预览每 260ms 刷新时
    // 不重复遍历整棵树，仅在换根或完整结果安装时重算。
    let summary = match app.tree.as_ref() {
        Some(tree) => {
            let totals = app.frame_cache.category_totals(tree, app.tree_version);
            Some(ScanSummary {
                root: tree.root_path.display().to_string(),
                size: tree.total_size(),
                files: tree.total_files(),
                dirs: tree.total_dirs(),
                elapsed_ms: tree.elapsed_ms,
                errors: tree.permission_errors,
                links: tree.skipped_links,
                cancelled: tree.cancelled,
                preview: app.tree_is_preview,
                totals,
                ads: tree.total_streams(),
                ads_bytes: tree.total_stream_bytes(),
            })
        }
        None => None,
    };
    let data = SidebarData {
        lang: app.lang,
        palette: app.palette,
        disks: app.disks.clone(),
        current_volume: app.current_volume_index(),
        tags: app.tags.tags().to_vec(),
        tags_full: app.tags.full(),
        cached: app
            .cache
            .iter()
            .enumerate()
            .map(|(index, (path, tree))| (index, path.display().to_string(), tree.total_size()))
            .collect(),
        snapshot_available: app.snapshot_available,
        summary,
    };
    let mut actions = SidebarActions::default();

    egui::Panel::left("volumes")
        .resizable(true)
        .default_size(252.0)
        .min_size(210.0)
        .max_size(380.0)
        .frame(
            egui::Frame::NONE
                .fill(data.palette.panel)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 8,
                    top: 4,
                    bottom: 6,
                }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    volumes::show(ui, &data, &mut actions);
                    scan_summary::show(ui, &data);
                    cache::show(ui, &data, &mut actions);
                    tags::show(ui, &data, &mut actions);
                });
        });

    if actions.refresh {
        app.disks = DiskInfo::list();
    }
    if let Some(path) = actions.scan_request {
        app.request_scan(path);
    }
    if let Some(index) = actions.remove_tag {
        app.remove_tag(index);
    }
    if let Some(index) = actions.open_cache {
        app.open_cached(index);
    }
    if actions.restore_snapshot {
        app.restore_snapshot();
    }
    if actions.add_tag {
        app.tag_dialog = Some(crate::ui::dialogs::TagDialog::new());
    }
}
