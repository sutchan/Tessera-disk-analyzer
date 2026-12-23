use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::app::App;

mod scope;

pub(crate) use scope::export_scope_note;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Json,
    Csv,
    Html,
}

impl ExportKind {
    pub fn label(self) -> &'static str {
        match self {
            ExportKind::Json => "JSON",
            ExportKind::Csv => "CSV",
            ExportKind::Html => "HTML",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            ExportKind::Json => "json",
            ExportKind::Csv => "csv",
            ExportKind::Html => "html",
        }
    }
}

pub struct ExportDialog {
    pub kind: ExportKind,
    pub path: String,
    pub error: Option<String>,
}

impl ExportDialog {
    pub fn new(kind: ExportKind) -> Self {
        let folder = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let file = format!(
            "tessera-report-{}.{}",
            tessera::format::unix_now(),
            kind.extension()
        );
        Self {
            kind,
            path: folder.join(file).display().to_string(),
            error: None,
        }
    }
}

pub fn export(app: &mut App, ctx: &egui::Context) {
    let Some(mut dialog) = app.export.take() else {
        return;
    };
    let palette = app.palette;
    let lang = app.lang;
    // Scope wording mirrors `App::export_to`; only the text changes, never the
    // actual filtering done by each exporter.
    let scope = export_scope_note(
        dialog.kind,
        app.view().filter.min_size,
        app.view().filter_active(),
        lang,
    );
    let mut open = true;
    let mut confirmed: Option<PathBuf> = None;
    let mut cancelled = false;

    egui::Window::new(format!(
        "{} {}",
        lang.t("Export report", "导出报告"),
        dialog.kind.label()
    ))
    .id(egui::Id::unique("dialog-export"))
    .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(match dialog.kind {
                    ExportKind::Json => lang.t(
                        "Full tree with names, byte sizes and folder structure (JSON).",
                        "完整目录树，包含名称、字节大小和文件夹结构（JSON）。",
                    ),
                    ExportKind::Csv => lang.t(
                        "One row per file, largest first: path, bytes, size, extension, category.",
                        "每个文件一行，按大小从大到小：路径、字节、大小、扩展名、类别。",
                    ),
                    ExportKind::Html => lang.t(
                        "Self-contained page with an SVG treemap, legend and the largest files. Uses the active view's filter.",
                        "单文件页面，内嵌 SVG 树图、图例和最大文件列表；使用当前视图的过滤条件。",
                    ),
                })
                .size(11.5)
                .color(palette.dim),
            );
            ui.label(
                RichText::new(scope)
                    .size(11.0)
                    .color(palette.text),
            );
            ui.add_space(6.0);
            ui.label(RichText::new(lang.t("Output file", "输出文件")).size(11.5));
            let width = (ui.available_width() - 8.0).max(220.0);
            let response = ui.add_sized(
                [width, 24.0],
                egui::TextEdit::singleline(&mut dialog.path)
                    .id_salt("export-path-input")
                    .margin(egui::Margin::symmetric(6, 4)),
            );
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                confirmed = Some(PathBuf::from(dialog.path.trim()));
            }
            if let Some(error) = &dialog.error {
                ui.label(RichText::new(error).size(11.0).color(palette.error));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .push_id("export-dialog-confirm", |ui| {
                        ui.button(RichText::new(lang.t("Export", "导出")).strong())
                    })
                    .inner
                    .clicked()
                {
                    confirmed = Some(PathBuf::from(dialog.path.trim()));
                }
                if ui
                    .push_id("export-dialog-cancel", |ui| {
                        ui.button(lang.t("Cancel", "取消"))
                    })
                    .inner
                    .clicked()
                {
                    cancelled = true;
                }
            });
        });

    if !open || cancelled {
        app.export = None;
        return;
    }
    if let Some(path) = confirmed {
        match app.export_to(dialog.kind, &path) {
            Ok(message) => {
                app.export = None;
                app.set_status(message);
            }
            Err(error) => {
                dialog.error = Some(error);
                app.export = Some(dialog);
            }
        }
    } else {
        app.export = Some(dialog);
    }
}

#[cfg(test)]
mod tests;
