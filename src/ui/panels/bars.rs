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

pub fn filter_bar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let lang = app.lang;
    let active = app.active;
    let mut changed = false;
    let mut clear = false;
    let mut depth_delta: i8 = 0;

    {
        let view = &mut app.views[active];
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.lang.t("Filter", "过滤"))
                    .size(11.0)
                    .color(palette.dim),
            );
            let width = (ui.available_width() - 250.0).clamp(180.0, 520.0);
            let response = ui.add_sized(
                [width, 22.0],
                egui::TextEdit::singleline(&mut view.filter_text)
                    .id_salt(("view-filter-input", active))
                    .hint_text(">10mb   *.mp4   type:video   name:cache")
                    .margin(egui::Margin::symmetric(6, 3)),
            );
            if response.changed() {
                changed = true;
            }
            if ui
                .push_id("filter-clear", |ui| {
                    ui.small_button(app.lang.t("Clear", "清空"))
                })
                .inner
                .clicked()
            {
                clear = true;
            }
            ui.separator();
            ui.label(
                RichText::new(app.lang.t("Depth", "深度"))
                    .size(11.0)
                    .color(palette.dim),
            );
            if ui
                .push_id("filter-depth-minus", |ui| ui.small_button("-"))
                .inner
                .on_hover_text(app.lang.t("Shallower", "减少层级"))
                .clicked()
            {
                depth_delta -= 1;
            }
            ui.label(
                RichText::new(view.depth_limit.to_string())
                    .size(11.5)
                    .strong(),
            );
            if ui
                .push_id("filter-depth-plus", |ui| ui.small_button("+"))
                .inner
                .on_hover_text(app.lang.t("Deeper", "增加层级"))
                .clicked()
            {
                depth_delta += 1;
            }
            if !view.filter.is_empty() {
                ui.separator();
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        app.lang.t("showing", "显示"),
                        view.filter.describe_for(lang)
                    ))
                    .size(11.0)
                    .color(palette.accent),
                );
            }
        });
    }

    let filter_errors = app.views[active].filter_errors.clone();
    if !filter_errors.is_empty() {
        ui.push_id("filter-error-row", |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("⚠ {}", filter_errors.join(" · ")))
                        .size(11.0)
                        .color(palette.error),
                );
                if ui
                    .push_id("filter-error-clear", |ui| {
                        ui.small_button(lang.t("Clear", "清空"))
                    })
                    .inner
                    .clicked()
                {
                    clear = true;
                }
            });
        });
    }

    if clear {
        app.clear_filter();
    } else if changed {
        app.apply_filter();
    }
    if depth_delta != 0 {
        let view = &mut app.views[app.active];
        let next = (view.depth_limit as i16 + depth_delta as i16).clamp(1, 9) as u8;
        view.depth_limit = next;
    }
}
