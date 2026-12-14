use super::*;

use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};

use tessera::format::{human_count, human_duration, human_size};

use crate::ui::text::fit;

/// Initial status for a start path that does not exist.
pub(super) fn missing_path_status(
    lang: tessera::i18n::Lang,
    start_path: &Option<std::path::PathBuf>,
) -> Option<(String, Instant)> {
    if start_path.as_ref().is_some_and(|path| !path.exists()) {
        Some((
            lang.t(
                "That path does not exist — pick another folder.",
                "该路径不存在，请选择其他文件夹。",
            )
            .to_string(),
            Instant::now(),
        ))
    } else {
        None
    }
}

impl App {
    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;
        let mut toggle_theme = false;
        let mut toggle_lang = false;
        let lang = self.lang;
        egui::Panel::bottom("status")
            .exact_size(28.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 10,
                        top: 4,
                        bottom: 4,
                    }),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some((message, at)) = &self.status {
                        let color = if at.elapsed() < Duration::from_secs(8) {
                            palette.text
                        } else {
                            palette.dim
                        };
                        ui.label(
                            RichText::new(fit(message, 720.0, 11.5))
                                .size(11.5)
                                .color(color),
                        );
                    } else if let Some(tree) = &self.tree {
                        let stats = match lang {
                            tessera::i18n::Lang::En => format!(
                                "{}  ·  {} files  ·  {} folders  ·  scanned in {}",
                                human_size(tree.total_size()),
                                human_count(tree.total_files()),
                                human_count(tree.total_dirs()),
                                human_duration(tree.elapsed_ms)
                            ),
                            tessera::i18n::Lang::ZhCn => format!(
                                "{}  ·  {} 个文件  ·  {} 个文件夹  ·  用时 {}",
                                human_size(tree.total_size()),
                                human_count(tree.total_files()),
                                human_count(tree.total_dirs()),
                                human_duration(tree.elapsed_ms)
                            ),
                        };
                        ui.label(RichText::new(stats).size(11.5).color(palette.dim));
                    } else {
                        ui.label(
                            RichText::new(lang.t("Ready", "就绪"))
                                .size(11.5)
                                .color(palette.dim),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} v{}",
                                tessera::APP_NAME,
                                env!("CARGO_PKG_VERSION")
                            ))
                            .size(11.0)
                            .color(palette.dim),
                        );
                        if ui
                            .push_id("status-theme-toggle", |ui| {
                                ui.add(egui::Button::new(
                                    RichText::new(self.theme.toggle_label(self.lang)).size(11.0),
                                ))
                            })
                            .inner
                            .clicked()
                        {
                            toggle_theme = true;
                        }
                        if ui
                            .push_id("status-lang-toggle", |ui| {
                                ui.add(egui::Button::new(
                                    RichText::new(match self.lang {
                                        tessera::i18n::Lang::En => "中文",
                                        tessera::i18n::Lang::ZhCn => "EN",
                                    })
                                    .size(11.0),
                                ))
                            })
                            .inner
                            .on_hover_text(self.lang.t("Switch language", "切换语言"))
                            .clicked()
                        {
                            toggle_lang = true;
                        }
                        if let Some(tree) = &self.tree {
                            if tree.permission_errors > 0 {
                                let errors = match self.lang {
                                    tessera::i18n::Lang::En => {
                                        format!("{} unreadable", tree.permission_errors)
                                    }
                                    tessera::i18n::Lang::ZhCn => {
                                        format!("{} 项无法读取", tree.permission_errors)
                                    }
                                };
                                ui.label(RichText::new(errors).size(11.0).color(palette.error));
                            }
                        }
                    });
                });
            });
        if toggle_theme {
            self.theme = self.theme.toggle();
            self.settings.theme = self.theme;
            self.save_settings();
        }
        if toggle_lang {
            self.lang = match self.lang {
                tessera::i18n::Lang::En => tessera::i18n::Lang::ZhCn,
                tessera::i18n::Lang::ZhCn => tessera::i18n::Lang::En,
            };
            self.settings.lang = self.lang;
            self.save_settings();
        }
    }
}
