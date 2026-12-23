//! Export drop-down kept separate from the main toolbar row so each file
//! stays focused and under the 200-line module limit.

use eframe::egui::{self, RichText};

use tessera::i18n::Lang;

use crate::app::App;
use crate::ui::dialogs::{ExportDialog, ExportKind};

pub(super) const EXPORT_TOOLTIP: (&str, &str) = (
    "Export the current scan as JSON, CSV or HTML",
    "把当前扫描导出为 JSON、CSV 或 HTML",
);
/// 导出菜单宽度，行内菜单与溢出菜单共用。
pub(super) const MENU_WIDTH: f32 = 216.0;

pub(super) fn export_menu(app: &mut App, ui: &mut egui::Ui) {
    let mut export = None;
    let has_tree = app.tree.is_some();
    let lang = app.lang;
    ui.add_enabled_ui(has_tree, |ui| {
        let menu = ui
            .push_id("toolbar-export-menu", |ui| {
                ui.menu_button(
                    RichText::new(lang.t("Export ▼", "导出 ▼")).size(12.5),
                    |ui| {
                        if let Some(kind) = export_entries(ui, lang) {
                            export = Some(kind);
                            ui.close();
                        }
                    },
                )
            })
            .inner;
        menu.response
            .on_hover_text(lang.t(EXPORT_TOOLTIP.0, EXPORT_TOOLTIP.1));
    });
    if let Some(kind) = export {
        app.export = Some(ExportDialog::new(kind));
    }
}

/// 导出三项（HTML / JSON / CSV）的共享菜单体：行内「导出 ▼」与极窄档
/// `···` 溢出菜单的「导出…」子入口都调用它，避免导出逻辑出现两份。
pub(super) fn export_entries(ui: &mut egui::Ui, lang: Lang) -> Option<ExportKind> {
    let mut export = None;
    ui.set_min_width(MENU_WIDTH);
    for (kind, description) in [
        (ExportKind::Json, lang.t("full tree data", "完整树数据")),
        (ExportKind::Csv, lang.t("file list", "文件清单")),
        (ExportKind::Html, lang.t("visual report", "可视化报告")),
    ] {
        let label = format!("{}  ·  {}", kind.label(), description);
        let id = match kind {
            ExportKind::Json => "toolbar-export-json",
            ExportKind::Csv => "toolbar-export-csv",
            ExportKind::Html => "toolbar-export-html",
        };
        if ui
            .push_id(id, |ui| {
                ui.add_sized(
                    [MENU_WIDTH, 24.0],
                    egui::Button::new(RichText::new(label).size(12.0)),
                )
            })
            .inner
            .clicked()
        {
            export = Some(kind);
            ui.close();
        }
    }
    export
}
