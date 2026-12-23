//! Breadcrumb bar above the treemap; the filter bar lives in `bars/`.

use eframe::egui::{self, RichText};

use tessera::model::NodeId;

use crate::app::App;
use crate::ui::text::shorten;

pub fn breadcrumbs(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let focus = app.view().focus;
    let mut chain: Vec<(NodeId, String, bool)> = Vec::new();
    if let Some(tree) = &app.tree {
        let mut ancestors = tree.ancestors(focus);
        ancestors.push(focus);
        for id in ancestors {
            let label = if id == tree.root {
                shorten(&tree.root_path.display().to_string(), 16)
            } else {
                shorten(&tree.node(id).name, 22)
            };
            chain.push((id, label, id == focus));
        }
    }

    let mut clicked: Option<NodeId> = None;
    ui.horizontal(|ui| {
        if ui
            .push_id("breadcrumb-back", |ui| {
                ui.small_button(app.lang.t("Back", "后退"))
            })
            .inner
            .on_hover_text(app.lang.t("Previous folder", "上一个文件夹"))
            .clicked()
        {
            app.go_back();
        }
        if ui
            .push_id("breadcrumb-up", |ui| {
                ui.small_button(app.lang.t("Up", "上级"))
            })
            .inner
            .on_hover_text(app.lang.t("Parent folder", "父文件夹"))
            .clicked()
        {
            app.go_up();
        }
        if ui
            .push_id("breadcrumb-rescan", |ui| {
                ui.small_button(app.lang.t("Rescan", "重新扫描"))
            })
            .inner
            .on_hover_text(app.lang.t("Scan again (F5)", "再次扫描（F5）"))
            .clicked()
        {
            app.rescan();
        }
        if !chain.is_empty() {
            ui.separator();
        }
        for (index, (id, label, is_focus)) in chain.iter().enumerate() {
            if index > 0 {
                ui.label(RichText::new("›").color(palette.dim).size(11.0));
            }
            if ui
                .push_id(("breadcrumb-node", *id), |ui| {
                    ui.selectable_label(*is_focus, RichText::new(label).size(11.5))
                })
                .inner
                .clicked()
            {
                clicked = Some(*id);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{} {}/{}",
                    app.lang.t("View", "视图"),
                    app.active + 1,
                    app.layout.count()
                ))
                .size(10.5)
                .color(palette.dim),
            );
        });
    });
    if let Some(id) = clicked {
        app.focus_node(id);
    }
}

mod filter;

pub use filter::filter_bar;
