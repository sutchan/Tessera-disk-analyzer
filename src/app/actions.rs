//! Keyboard / drag-and-drop actions and report export.

use std::path::Path;

use eframe::egui;

use crate::ui::dialogs::{ExportKind, Picker};
use tessera::format::human_size;

use super::{App, ViewLayout};

#[cfg(test)]
mod tests;

/// Shared wording for a failed report write, so JSON, CSV and HTML cannot
/// drift apart over time.
fn export_write_error(path: &Path, err: &std::io::Error, lang: tessera::i18n::Lang) -> String {
    match lang {
        tessera::i18n::Lang::En => format!("Could not write {}: {err}", path.display()),
        tessera::i18n::Lang::ZhCn => format!("无法写入 {}：{err}", path.display()),
    }
}

/// What a single Escape press should do.
///
/// Two-level semantics only: close the topmost overlay, otherwise go up one
/// level. There is deliberately no "stop scan" action here — stopping a scan
/// is destructive and only available from the explicit Stop buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EscapeAction {
    CloseHelp,
    CloseSettings,
    CloseTags,
    CloseExport,
    ClosePicker,
    GoUp,
}

/// Priority follows the overlay draw order in `App::ui` (later drawn = on top):
/// help, settings, tags, export, picker.
pub(crate) fn escape_action(
    help_open: bool,
    settings_open: bool,
    tags_open: bool,
    export_open: bool,
    picker_open: bool,
) -> EscapeAction {
    if help_open {
        EscapeAction::CloseHelp
    } else if settings_open {
        EscapeAction::CloseSettings
    } else if tags_open {
        EscapeAction::CloseTags
    } else if export_open {
        EscapeAction::CloseExport
    } else if picker_open {
        EscapeAction::ClosePicker
    } else {
        EscapeAction::GoUp
    }
}

impl App {
    // ----- egui ---------------------------------------------------------

    pub(crate) fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .first()
                .map(|file| file.path().to_path_buf())
        });
        if let Some(path) = dropped {
            self.request_scan(path);
        }
    }

    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context) {
        // 文本框获得键盘焦点时，所有快捷键（含 Esc / Backspace）都让给输入：
        // 否则在路径/过滤框里按 Ctrl+O、F5 会误触发选择器或整盘重扫。
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let mut layout_request: Option<ViewLayout> = None;
        ctx.input_mut(|input| {
            if input.key_pressed(egui::Key::F5) {
                self.rescan();
            }
            if input.modifiers.command && input.key_pressed(egui::Key::O) {
                self.open_picker();
            }
            if input.modifiers.command {
                if input.key_pressed(egui::Key::Num1) {
                    layout_request = Some(ViewLayout::One);
                } else if input.key_pressed(egui::Key::Num2) {
                    layout_request = Some(ViewLayout::Two);
                } else if input.key_pressed(egui::Key::Num4) {
                    layout_request = Some(ViewLayout::Quad);
                }
            }
        });
        if let Some(layout) = layout_request {
            self.set_layout(layout);
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            match escape_action(
                self.help_open,
                self.settings_open,
                self.tag_dialog.is_some(),
                self.export.is_some(),
                self.picker_open,
            ) {
                EscapeAction::CloseHelp => self.help_open = false,
                EscapeAction::CloseSettings => self.settings_open = false,
                EscapeAction::CloseTags => self.tag_dialog = None,
                EscapeAction::CloseExport => self.export = None,
                EscapeAction::ClosePicker => self.picker_open = false,
                EscapeAction::GoUp => self.go_up(),
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Backspace)) {
            self.go_up();
        }
    }

    pub fn open_picker(&mut self) {
        self.picker = Picker::new(Path::new(&self.path_input), self.lang);
        self.picker_open = true;
    }

    pub fn export_to(&mut self, kind: ExportKind, path: &Path) -> Result<String, String> {
        let Some(tree) = &self.tree else {
            return Err(self
                .lang
                .t(
                    "There is nothing to export yet.",
                    "还没有可导出的扫描结果。",
                )
                .to_string());
        };
        let lang = self.lang;
        let min_size = self.view().filter.min_size.unwrap_or(0);
        let options = tessera::export::ExportOptions {
            max_depth: None,
            min_size,
        };
        let outcome = match kind {
            ExportKind::Json => tessera::export::write_json(tree, path, options)
                .map(|bytes| match lang {
                    tessera::i18n::Lang::En => format!(
                        "JSON report written to {} ({})",
                        path.display(),
                        human_size(bytes)
                    ),
                    tessera::i18n::Lang::ZhCn => format!(
                        "JSON 报告已写入 {}（{}）",
                        path.display(),
                        human_size(bytes)
                    ),
                })
                .map_err(|err| export_write_error(path, &err, lang)),
            ExportKind::Csv => tessera::export::write_csv(tree, path, None, 0)
                .map(|rows| match lang {
                    tessera::i18n::Lang::En => {
                        format!("CSV report written to {} ({} rows)", path.display(), rows)
                    }
                    tessera::i18n::Lang::ZhCn => {
                        format!("CSV 报告已写入 {}（{} 行）", path.display(), rows)
                    }
                })
                .map_err(|err| export_write_error(path, &err, lang)),
            ExportKind::Html => {
                let view = self.view();
                let filtered = view.filter_active().then(|| view.filtered.clone());
                tessera::export::write_html(tree, path, options, filtered.as_deref())
                    .map(|bytes| match lang {
                        tessera::i18n::Lang::En => format!(
                            "HTML report written to {} ({})",
                            path.display(),
                            human_size(bytes)
                        ),
                        tessera::i18n::Lang::ZhCn => format!(
                            "HTML 报告已写入 {}（{}）",
                            path.display(),
                            human_size(bytes)
                        ),
                    })
                    .map_err(|err| export_write_error(path, &err, lang))
            }
        };
        outcome
    }
}
