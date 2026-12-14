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

    let mut header_action = None;
    let mut child_action = None;
    let mut file_action = None;
    egui::Panel::right("details")
        .resizable(true)
        .default_size(272.0)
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
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    header_action = header::show(ui, &data);
                    ui.add_space(6.0);
                    ui.separator();
                    child_action = children::show(ui, &data);
                    file_action = files::show(ui, &data);
                });
        });

    if let Some(action) = header_action {
        app.file_manager(focus, action);
    }
    if let Some((id, zoom)) = child_action {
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
    if let Some(id) = file_action {
        app.reveal_in_tree(id);
    }
}
