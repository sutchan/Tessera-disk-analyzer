use std::path::PathBuf;

use eframe::egui::{self, RichText};

use tessera::format::human_size;
use tessera::i18n::Lang;

use crate::app::App;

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

/// Explain, per export kind, which filters actually apply so users do not
/// assume every format honours the view filter. Wording only; behaviour lives
/// in `App::export_to`.
pub(crate) fn export_scope_note(
    kind: ExportKind,
    min_size: Option<u64>,
    filter_active: bool,
    lang: Lang,
) -> String {
    match kind {
        ExportKind::Json => match min_size {
            Some(min) => match lang {
                Lang::En => format!(
                    "Scope: keeps the current minimum-size rule (≥ {}); other filter rules are ignored.",
                    human_size(min)
                ),
                Lang::ZhCn => format!(
                    "口径：沿用当前的最小大小规则（≥ {}）；其余过滤条件不生效。",
                    human_size(min)
                ),
            },
            None => lang
                .t(
                    "Scope: no minimum-size rule is set — the full tree is exported.",
                    "口径：未设置最小大小规则——导出完整目录树。",
                )
                .to_string(),
        },
        ExportKind::Csv => lang
            .t(
                "Scope: exports the full list of files, ignoring all filters.",
                "口径：导出完整文件列表，忽略所有过滤条件。",
            )
            .to_string(),
        ExportKind::Html => {
            if filter_active {
                lang.t(
                    "Scope: applies the current view's filter.",
                    "口径：应用当前视图的过滤条件。",
                )
                .to_string()
            } else {
                lang.t(
                    "Scope: no filter is active — all entries are included.",
                    "口径：当前无过滤条件——包含全部条目。",
                )
                .to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{export_scope_note, ExportKind};
    use tessera::i18n::Lang;

    #[test]
    fn csv_scope_always_reports_the_full_list() {
        for lang in Lang::ALL {
            let note = export_scope_note(ExportKind::Csv, Some(1024), true, lang);
            let expected = match lang {
                Lang::En => "full list",
                Lang::ZhCn => "完整文件列表",
            };
            assert!(note.contains(expected), "note was: {note}");
        }
    }

    #[test]
    fn json_scope_mentions_the_size_rule_only_when_present() {
        let en = export_scope_note(ExportKind::Json, Some(10 * 1024 * 1024), true, Lang::En);
        assert!(en.contains("minimum-size"), "note was: {en}");
        assert!(en.contains("10"), "note was: {en}");

        let zh = export_scope_note(ExportKind::Json, Some(10 * 1024 * 1024), true, Lang::ZhCn);
        assert!(zh.contains("最小大小"), "note was: {zh}");

        let empty = export_scope_note(ExportKind::Json, None, false, Lang::En);
        assert!(empty.contains("full tree"), "note was: {empty}");
    }

    #[test]
    fn html_scope_reflects_whether_a_filter_is_active() {
        let active = export_scope_note(ExportKind::Html, None, true, Lang::ZhCn);
        assert!(active.contains("过滤条件"), "note was: {active}");

        let idle = export_scope_note(ExportKind::Html, None, false, Lang::En);
        assert!(idle.contains("no filter"), "note was: {idle}");
    }
}
