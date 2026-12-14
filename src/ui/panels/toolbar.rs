use eframe::egui::{self, RichText};

use crate::app::{App, ViewLayout};

use super::{toolbar_actions, toolbar_export};
use super::toolbar_metrics as m;

pub fn toolbar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    egui::Panel::top("toolbar")
        .exact_size(m::HEIGHT)
        .frame(
            egui::Frame::NONE
                .fill(palette.panel)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 10,
                    top: 7,
                    bottom: 7,
                }),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.available_width() >= m::FULL_BRAND_MIN_WIDTH {
                    let mark = ui
                        .push_id("toolbar-brand-mark", |ui| {
                            crate::ui::brand::app_icon(ui, 20.0)
                        })
                        .inner;
                    if mark
                        .on_hover_text(app.lang.t(
                            "Tessera — double-click to scan the next disk volume",
                            "Tessera — 双击扫描下一个磁盘卷",
                        ))
                        .double_clicked()
                    {
                        app.cycle_volume();
                    }
                    ui.add_space(5.0);
                }
                let brand = ui
                    .push_id("toolbar-brand", |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(tessera::APP_NAME)
                                    .size(19.0)
                                    .strong()
                                    .color(palette.accent),
                            )
                            .sense(egui::Sense::click()),
                        )
                    })
                    .inner
                    .on_hover_text(app.lang.t(
                        "Double-click to scan the next disk volume",
                        "双击扫描下一个磁盘卷",
                    ));
                if brand.double_clicked() {
                    app.cycle_volume();
                }
                ui.add_space(4.0);
                toolbar_actions::volume_switch(app, ui);
                ui.add_space(6.0);

                let scanning = app.scanner.is_some();
                let buttons_width = m::BUTTONS_WIDTH;
                let input_width = (ui.available_width() - buttons_width)
                    .clamp(m::INPUT_MIN_WIDTH, m::INPUT_MAX_WIDTH);
                let response = ui.add_sized(
                    [input_width, m::ROW_HEIGHT],
                    egui::TextEdit::singleline(&mut app.path_input)
                        .id_salt("scan-path-input")
                        .hint_text(app.lang.t("Folder or file to scan", "要扫描的文件夹或文件"))
                        .margin(egui::Margin::symmetric(6, 4)),
                );
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                let primary = if scanning {
                    ui.push_id("toolbar-stop", |ui| {
                        ui.add_sized(
                            [m::PRIMARY_BUTTON_WIDTH, m::ROW_HEIGHT],
                            egui::Button::new(
                                RichText::new(app.lang.t("Stop", "停止")).color(palette.error),
                            )
                            .fill(palette.panel_alt)
                            .stroke(egui::Stroke::new(1.0, palette.error)),
                        )
                    })
                    .inner
                    .on_hover_text(app.lang.t("Stop the current scan", "停止当前扫描"))
                } else {
                    ui.push_id("toolbar-scan", |ui| {
                        ui.add_sized(
                            [m::PRIMARY_BUTTON_WIDTH, m::ROW_HEIGHT],
                            egui::Button::new(
                                RichText::new(app.lang.t("Scan", "扫描"))
                                    .strong()
                                    .color(palette.text),
                            )
                            .fill(palette.accent_soft)
                            .stroke(egui::Stroke::new(1.0, palette.accent)),
                        )
                    })
                    .inner
                    .on_hover_text(app.lang.t("Scan the path on the left", "扫描左侧路径"))
                };
                if enter {
                    toolbar_actions::submit_path(app);
                } else if primary.clicked() {
                    if scanning {
                        app.stop_scan();
                    } else {
                        toolbar_actions::submit_path(app);
                    }
                }

                if ui
                    .push_id("toolbar-open", |ui| ui.button(app.lang.t("Open…", "打开…")))
                    .inner
                    .clicked()
                {
                    app.open_picker();
                }

                toolbar_export::export_menu(app, ui);

                ui.separator();
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for layout in ViewLayout::ALL {
                        let selected = app.layout == layout;
                        if ui
                            .push_id(("toolbar-view-layout", layout.count()), |ui| {
                                ui.selectable_label(
                                    selected,
                                    RichText::new(layout.label()).size(11.0),
                                )
                            })
                            .inner
                            .on_hover_text(layout.description(app.lang))
                            .clicked()
                        {
                            app.set_layout(layout);
                        }
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    toolbar_actions::settings_button(app, ui);
                    toolbar_actions::help_icon(app, ui);
                });
            });
        });
}
