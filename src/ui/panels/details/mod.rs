//! Right-hand details panel: focused node, its children and global top files.

use eframe::egui::{self, Color32};

use crate::app::App;
use crate::ui::theme::Palette;
use tessera::model::NodeId;

mod children;
mod data;
mod files;
mod header;
mod rows;

pub(super) struct DetailsData {
    pub lang: tessera::i18n::Lang,
    pub palette: Palette,
    pub selected: Option<NodeId>,
    pub focus_name: String,
    pub focus_path: String,
    pub focus_size: u64,
    pub focus_files: u64,
    pub focus_dirs: u64,
    pub focus_streams: u32,
    pub focus_stream_bytes: u64,
    pub focus_tags: u16,
    pub focus_is_dir: bool,
    pub tag_list: Vec<(String, u32)>,
    pub children: Vec<(NodeId, String, u64, Color32, bool)>,
    pub child_total: usize,
    pub top_files: Vec<(NodeId, String, u64, Color32)>,
}

/// 常驻面板的默认宽度（窄窗抽屉也沿用同一宽度）。
const PREFERRED_WIDTH: f32 = 272.0;

/// 本帧面板上的一次被动点击：文件管理器按钮 / 子项行 / 最大文件行。
#[derive(Default)]
struct DetailsActions {
    header: Option<crate::app::FileManagerAction>,
    child: Option<(NodeId, bool)>,
    file: Option<NodeId>,
}

pub fn details(app: &mut App, ui: &mut egui::Ui) {
    // The details panel is painted before the center panes this frame. Refresh
    // the active filter here so its byte weights cannot lag one frame behind.
    app.ensure_filtered(app.active);
    let Some(data) = data::build(app) else {
        return;
    };
    let palette = data.palette;
    let focus = app
        .views
        .get(app.active)
        .map(|view| view.focus)
        .unwrap_or(0);

    let mut actions = DetailsActions::default();
    if crate::ui::drawer::should_collapse(ui.ctx().content_rect().width()) {
        // 窄窗：面板折叠为覆盖式抽屉，不占 SidePanel 宽度（由 `App::ui` 保证
        // 只在抽屉被唤出时才调用本函数）。点背板 / Esc / `×` 收起。
        let close = crate::ui::drawer::show(
            ui.ctx(),
            egui::Id::unique("details-drawer"),
            crate::ui::drawer::Edge::Right,
            super::toolbar_metrics::HEIGHT,
            palette,
            data.lang,
            data.lang.t("Details", "详情"),
            PREFERRED_WIDTH,
            |ui| body(ui, &data, &mut actions),
        );
        if close {
            app.details_drawer_open = false;
        }
    } else {
        egui::Panel::right("details")
            .resizable(true)
            .default_size(PREFERRED_WIDTH)
            .min_size(228.0)
            .max_size(420.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 10,
                        top: 4,
                        bottom: 6,
                    }),
            )
            .show(ui, |ui| body(ui, &data, &mut actions));
    }

    if let Some(action) = actions.header {
        app.file_manager(focus, action);
    }
    if let Some((id, zoom)) = actions.child {
        if zoom {
            app.reveal_in_tree(id);
        } else {
            app.views[app.active].selected = Some(id);
            if let Some(tree) = &app.tree {
                if tree.node(id).is_dir() {
                    app.focus_node(id);
                }
            }
        }
    }
    if let Some(id) = actions.file {
        app.reveal_in_tree(id);
    }
}

/// 详情内容：标题栏、子项列表与最大文件。面板包裹与内容分离，窄窗抽屉复用同一份渲染。
fn body(ui: &mut egui::Ui, data: &DetailsData, actions: &mut DetailsActions) {
    egui::ScrollArea::vertical()
        .id_salt("details-scroll")
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            actions.header = header::show(ui, data);
            ui.add_space(6.0);
            ui.separator();
            actions.child = children::show(ui, data);
            actions.file = files::show(ui, data);
        });
}
