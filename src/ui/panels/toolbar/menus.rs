//! Ultra-tight toolbar tier: `···` popup holding Open… and the export menu.

use eframe::egui::{self, RichText};

use crate::app::App;
use crate::ui::dialogs::ExportDialog;

use super::m;
use super::toolbar_export;

/// 极窄档（窗口 < 620pt）把「打开…」「导出 ▼」收进 `···` 溢出菜单，
/// 省下的约 100px 让路径框、Scan/Stop 与右侧簇都不再重叠。
pub(super) fn overflow_menu(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let lang = app.lang;
    let has_tree = app.tree.is_some();
    let response = ui
        .push_id("toolbar-overflow-menu", |ui| {
            ui.add_sized(
                [m::OVERFLOW_BUTTON_WIDTH, m::ROW_HEIGHT],
                // egui 内置字体缺 U+22EF（⋯ 会渲染成豆腐块），用三个中点 ··· 等价呈现。
                egui::Button::new(RichText::new("···").size(15.0).strong().color(palette.text))
                    .fill(palette.panel_alt)
                    .stroke(egui::Stroke::new(1.0, palette.border)),
            )
        })
        .inner
        .on_hover_text(lang.t(
            "More actions: Open… and Export…",
            "更多操作：打开… 与 导出…",
        ));

    let mut open_picker = false;
    let mut export = None;
    egui::Popup::from_toggle_button_response(&response)
        .id(egui::Id::unique("toolbar-overflow-menu-popup"))
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_min_width(toolbar_export::MENU_WIDTH);
            if ui
                .push_id("toolbar-overflow-open", |ui| {
                    ui.add_sized(
                        [toolbar_export::MENU_WIDTH, 24.0],
                        egui::Button::new(RichText::new(lang.t("Open…", "打开…")).size(12.0)),
                    )
                })
                .inner
                .on_hover_text(lang.t("Open a folder or file picker", "打开文件夹或文件选择器"))
                .clicked()
            {
                open_picker = true;
                ui.close();
            }
            ui.add_enabled_ui(has_tree, |ui| {
                ui.push_id("toolbar-overflow-export", |ui| {
                    ui.menu_button(
                        RichText::new(lang.t("Export…", "导出…")).size(12.0),
                        |ui| {
                            if let Some(kind) = toolbar_export::export_entries(ui, lang) {
                                export = Some(kind);
                                ui.close();
                            }
                        },
                    )
                })
                .inner
                .response
                .on_hover_text(lang.t(
                    toolbar_export::EXPORT_TOOLTIP.0,
                    toolbar_export::EXPORT_TOOLTIP.1,
                ));
            });
            if export.is_some() {
                ui.close();
            }
        });
    if open_picker {
        app.open_picker();
    }
    if let Some(kind) = export {
        app.export = Some(ExportDialog::new(kind));
    }
}
