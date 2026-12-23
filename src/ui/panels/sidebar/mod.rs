//! Left-hand sidebar: volumes, the current scan summary, cached scans and tags.
//!
//! The panel closure only renders; every mutation is recorded in
//! [`SidebarActions`] and applied after the panel closes, so painting never
//! borrows the app mutably.

use eframe::egui;

use tessera::tags::Tag;

use crate::app::{success_color, App, DiskInfo};
use crate::ui::theme::Palette;

mod cache;
mod scan_summary;
mod tags;
mod volumes;

pub(super) struct SidebarData {
    pub lang: tessera::i18n::Lang,
    pub palette: Palette,
    /// 完成态徽标的语义色（与状态栏同源，取自当前主题）。
    pub success: eframe::egui::Color32,
    pub disks: Vec<DiskInfo>,
    pub current_volume: Option<usize>,
    /// Candidate selection used for the accent outline (explicit click wins,
    /// otherwise the current volume). `current_volume` stays derived for `●`.
    pub selected_volume: Option<usize>,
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
    /// `Some(elapsed_ms)` 表示当前这棵树来自一次真实扫描的完整结果，
    /// 与状态栏的完成态徽标同源（`App::completion`）。
    pub completion_ms: Option<u64>,
    pub totals: [u64; 9],
    pub ads: u32,
    pub ads_bytes: u64,
}

#[derive(Default)]
pub(super) struct SidebarActions {
    pub refresh: bool,
    pub select_volume: Option<usize>,
    pub scan_request: Option<std::path::PathBuf>,
    pub remove_tag: Option<usize>,
    pub add_tag: bool,
    pub open_cache: Option<usize>,
    pub restore_snapshot: bool,
}

/// 常驻面板的默认宽度（窄窗抽屉也沿用同一宽度）。
const PREFERRED_WIDTH: f32 = 252.0;

pub fn sidebar(app: &mut App, ui: &mut egui::Ui) {
    let data = build_data(app);
    let mut actions = SidebarActions::default();

    if crate::ui::drawer::should_collapse(ui.ctx().content_rect().width()) {
        // 窄窗：面板折叠为覆盖式抽屉，不占 SidePanel 宽度（由 `App::ui` 保证
        // 只在抽屉被唤出时才调用本函数）。点背板 / Esc / `×` 收起。
        let close = crate::ui::drawer::show(
            ui.ctx(),
            egui::Id::unique("sidebar-drawer"),
            crate::ui::drawer::Edge::Left,
            super::toolbar_metrics::HEIGHT,
            data.palette,
            data.lang,
            data.lang.t("Sidebar", "侧栏"),
            PREFERRED_WIDTH,
            |ui| body(ui, &data, &mut actions),
        );
        if close {
            app.sidebar_drawer_open = false;
        }
    } else {
        egui::Panel::left("volumes")
            .resizable(true)
            .default_size(PREFERRED_WIDTH)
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
            .show(ui, |ui| body(ui, &data, &mut actions));
    }

    apply_actions(app, actions);
}

/// 侧栏内容：卷列表、扫描摘要、缓存与标签。面板包裹与内容分离，窄窗抽屉复用同一份渲染。
fn body(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    egui::ScrollArea::vertical()
        .id_salt("sidebar-scroll")
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            volumes::show(ui, data, actions);
            scan_summary::show(ui, data);
            cache::show(ui, data, actions);
            tags::show(ui, data, actions);
        });
}

/// 侧栏采集的数据：只随树内容与卷/标签状态变化。
fn build_data(app: &mut App) -> SidebarData {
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
                completion_ms: app.completion.as_ref().map(|badge| badge.elapsed_ms),
                totals,
                ads: tree.total_streams(),
                ads_bytes: tree.total_stream_bytes(),
            })
        }
        None => None,
    };
    SidebarData {
        lang: app.lang,
        palette: app.palette,
        success: success_color(app.theme),
        disks: app.disks.clone(),
        current_volume: app.current_volume_index(),
        selected_volume: app.effective_volume_index(),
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
    }
}

fn apply_actions(app: &mut App, actions: SidebarActions) {
    if actions.refresh {
        app.refresh_disks();
    }
    if let Some(index) = actions.select_volume {
        app.select_volume(index);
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
