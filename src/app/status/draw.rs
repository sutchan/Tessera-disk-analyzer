//! Drawing the bottom status bar and clearing transient messages.

use eframe::egui::{self, RichText};

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;

use crate::ui::text::{fit, text_width};

use super::super::App;
use super::{
    completion_companion, completion_detail, completion_label, status_color, status_icon,
    STATUS_FONT, STATUS_RIGHT_RESERVED,
};

impl App {
    /// Clears the transient status — including an Error that ignored the TTL —
    /// when a new operation (e.g. a scan) starts. The completion badge is
    /// intentionally untouched here.
    pub(crate) fn clear_status_message(&mut self) {
        self.status = None;
    }

    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;
        let success = palette.success;
        let lang = self.lang;
        let mut toggle_theme = false;
        let mut toggle_lang = false;
        // 容器 ID 用 domain-purpose 命名：`status-bar` 明确是底部整条容器，
        // 与内部 `status-*` 控件 ID 区分，避免 egui 作用域内 ID 语义含混。
        egui::Panel::bottom("status-bar")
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
                    // 左侧文本宽度随窗口变化：为右侧控件预留固定空间后裁剪，
                    // 不再使用旧的 720 常量（窄窗会被右侧按钮压掉）。
                    let mut budget = (ui.available_width() - STATUS_RIGHT_RESERVED).max(120.0);
                    let mut drew_something = false;

                    // 1) 常驻完成态徽标：不随时间变暗，永远排在瞬时消息之前。
                    if let Some(badge) = self.completion.as_ref() {
                        let label = completion_label(lang, badge.elapsed_ms);
                        let shown = fit(&label, budget, STATUS_FONT);
                        let detail = completion_detail(lang, badge);
                        ui.push_id("status-completion-badge", |ui| {
                            ui.label(
                                RichText::new(shown)
                                    .size(STATUS_FONT)
                                    .strong()
                                    .color(success),
                            )
                            .on_hover_text(detail);
                        });
                        budget = (budget - text_width(&label, STATUS_FONT) - 16.0).max(0.0);
                        drew_something = true;
                    }

                    // 2) 瞬时状态消息（按 kind 上色/加图标），否则回落到树统计。
                    if let Some(message) = self.status.as_ref() {
                        let color = status_color(message.kind, message.at.elapsed(), &palette);
                        let companion = self
                            .completion
                            .as_ref()
                            .and_then(|badge| completion_companion(lang, badge, message));
                        let text = match companion {
                            Some(line) => line,
                            None => format!("{}{}", status_icon(message.kind), message.text),
                        };
                        ui.push_id("status-message", |ui| {
                            ui.label(
                                RichText::new(fit(&text, budget, STATUS_FONT))
                                    .size(STATUS_FONT)
                                    .color(color),
                            );
                        });
                        drew_something = true;
                    } else if let Some(tree) = &self.tree {
                        let stats = match lang {
                            Lang::En => format!(
                                "{}  ·  {} files  ·  {} folders  ·  scanned in {}",
                                human_size(tree.total_size()),
                                human_count(tree.total_files()),
                                human_count(tree.total_dirs()),
                                human_duration(tree.elapsed_ms)
                            ),
                            Lang::ZhCn => format!(
                                "{}  ·  {} 个文件  ·  {} 个文件夹  ·  用时 {}",
                                human_size(tree.total_size()),
                                human_count(tree.total_files()),
                                human_count(tree.total_dirs()),
                                human_duration(tree.elapsed_ms)
                            ),
                        };
                        ui.push_id("status-tree-stats", |ui| {
                            ui.label(
                                RichText::new(fit(&stats, budget, STATUS_FONT))
                                    .size(STATUS_FONT)
                                    .color(palette.dim),
                            );
                        });
                        drew_something = true;
                    }

                    if !drew_something && self.completion.is_none() {
                        ui.push_id("status-ready", |ui| {
                            ui.label(
                                RichText::new(lang.t("Ready", "就绪"))
                                    .size(STATUS_FONT)
                                    .color(palette.dim),
                            );
                        });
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
