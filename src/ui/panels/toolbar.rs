//! Top toolbar: the panel frame and its single row of controls.
//! Narrow-window drawers, the overflow menu and path-field metrics live in
//! `toolbar/` so no source file exceeds the 200-line limit.

use eframe::egui::{self, RichText};

use crate::app::App;

use super::toolbar_metrics as m;
use super::{toolbar_actions, toolbar_export};
use path_field::path_hover_text;

mod drawers;
mod menus;
mod path_field;
mod views;

#[cfg(test)]
mod tests;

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
            let _ = row(app, ui);
        });
}

/// 工具栏单行内容。抽成独立函数，`m::layout` 的窄窗分档与抽屉唤出按钮
/// 都在这一处，测试也能复用同一布局（见 `narrow_row_still_fits`）。
///
/// 返回右侧按钮簇的水平余量：`簇左缘 - 簇前游标`，负值表示它与左侧控件重叠。
/// 正常绘制忽略它，测试用它守住窄窗档不被抽屉唤出按钮挤出屏幕。
fn row(app: &mut App, ui: &mut egui::Ui) -> f32 {
    let palette = app.palette;
    ui.horizontal(|ui| {
        // 窄窗分档：一档决定品牌、视图切换与按钮预留，见 toolbar_metrics。
        let layout = m::layout(ui.available_width());
        if layout.compact {
            // 窄窗档收紧行内间距（7 → 4），腾出的宽度正好装下抽屉唤出按钮。
            ui.spacing_mut().item_spacing.x = m::NARROW_SPACING;
        }
        if layout.brand_mark {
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
        if layout.brand_name {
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
        }
        toolbar_actions::volume_switch(app, ui);
        ui.add_space(6.0);

        let scanning = app.scanner.is_some();
        let input_width = (ui.available_width() - layout.buttons_width)
            .clamp(layout.input_min_width, m::INPUT_MAX_WIDTH);
        let response = ui.add_sized(
            [input_width, m::ROW_HEIGHT],
            egui::TextEdit::singleline(&mut app.path_input)
                .id_salt("scan-path-input")
                .hint_text(app.lang.t("Folder or file to scan", "要扫描的文件夹或文件"))
                .margin(egui::Margin::symmetric(6, 4)),
        );
        let response = match path_hover_text(&app.path_input, input_width, app.lang) {
            Some(hint) => response.on_hover_text(hint),
            None => response,
        };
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

        if layout.overflow_actions {
            menus::overflow_menu(app, ui);
        } else {
            if ui
                .push_id("toolbar-open", |ui| ui.button(app.lang.t("Open…", "打开…")))
                .inner
                .clicked()
            {
                app.open_picker();
            }
            toolbar_export::export_menu(app, ui);
        }

        ui.separator();
        if layout.inline_views {
            views::inline_views(app, ui);
        } else {
            drawers::view_layout_combo(app, ui, layout.compact);
        }
        let cursor_before = ui.cursor().min.x;
        let group = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toolbar_actions::settings_button(app, ui);
            toolbar_actions::help_icon(app, ui);
            // 窄窗下折叠的侧栏/详情改为抽屉，工具栏留一个唤出入口（见 drawer_toggles）。
            drawers::drawer_toggles(app, ui);
        });
        group.response.rect.left() - cursor_before
    })
    .inner
}
