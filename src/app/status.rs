use super::*;

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, RichText};

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;

use crate::ui::text::{char_width, fit};
use crate::ui::theme::{Palette, ThemeMode};

/// Status-bar font size; shared by `fit` so the budget math stays in sync.
const STATUS_FONT: f32 = 11.5;

/// How long a message keeps its fresh (bright) colour before dimming.
const STATUS_FRESH: Duration = Duration::from_secs(8);

/// How long transient Info/Success messages live before the sweep removes
/// them. Errors are exempt: they stay until the next operation clears them.
pub(crate) const STATUS_TTL: Duration = Duration::from_secs(10);

/// Width kept free for the right-hand cluster (language/theme buttons, version
/// label, unreadable counter) so the left text can never push them out.
const STATUS_RIGHT_RESERVED: f32 = 300.0;

/// Compatibility shim for the sidebar, which still imports this helper from
/// outside the current file domain. New code should read `Palette::success`;
/// keeping this as a thin delegate avoids a second source of truth for the
/// colour values.
pub(crate) fn success_color(mode: ThemeMode) -> Color32 {
    Palette::new(mode).success
}

/// Colour of a transient status message.
///
/// Error messages keep the error colour for their whole lifetime: an error that
/// fades into the dim grey looks like stale chatter. Success/Info keep the
/// existing "fresh for 8 s, then dim" behaviour. The success colour comes from
/// the shared palette (completion badge and status bar stay in sync).
pub(crate) fn status_color(kind: StatusKind, age: Duration, palette: &Palette) -> Color32 {
    let fresh = age < STATUS_FRESH;
    match kind {
        StatusKind::Error => palette.error,
        StatusKind::Success if fresh => palette.success,
        _ if fresh => palette.text,
        _ => palette.dim,
    }
}

/// When the persistent badge already says `✓ Scan complete · duration`, the
/// transient scan-success message should only add path and figures: showing
/// "✓ 扫描完成 …" twice reads as a duplicate. Other Success messages (export,
/// tag edits, …) keep their original wording. The text comes from the badge's
/// own data, so no string surgery on the apply.rs message is needed.
fn completion_companion(
    lang: Lang,
    badge: &CompletionBadge,
    message: &StatusMessage,
) -> Option<String> {
    let is_scan_success = message.kind == StatusKind::Success
        && match lang {
            Lang::En => message.text.starts_with("Scanned "),
            Lang::ZhCn => message.text.starts_with("扫描完成 "),
        };
    if !is_scan_success {
        return None;
    }
    Some(match lang {
        Lang::En => format!(
            "{} — {} / {} files",
            badge.root,
            human_size(badge.size),
            human_count(badge.files)
        ),
        Lang::ZhCn => format!(
            "{} — {} / {} 个文件",
            badge.root,
            human_size(badge.size),
            human_count(badge.files)
        ),
    })
}

/// Leading glyph for a status message. Info stays unadorned.
pub(crate) fn status_icon(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Info => "",
        StatusKind::Success => "✓ ",
        StatusKind::Error => "⚠ ",
    }
}

/// True once a transient Info/Success message is old enough to be discarded.
///
/// Errors never expire on their own: they remain visible until the next scan or
/// other operation replaces/clears the status. The completion badge is handled
/// separately and is never affected by this sweep.
pub(crate) fn status_expired(message: &StatusMessage, now: Instant) -> bool {
    if message.kind == StatusKind::Error {
        return false;
    }
    now.saturating_duration_since(message.at) > STATUS_TTL
}

/// The persistent completion wording used by both the status bar and the
/// sidebar summary: `✓ Scan complete · 12.3 s` / `✓ 扫描完成 · 用时 12.3 秒`.
///
/// `Lang::t` only takes `&'static str`, so the dynamic figure is formatted per
/// language branch instead.
pub(crate) fn completion_label(lang: Lang, elapsed_ms: u64) -> String {
    match lang {
        Lang::En => format!("✓ Scan complete · {}", human_duration(elapsed_ms)),
        Lang::ZhCn => format!("✓ 扫描完成 · 用时 {}", human_duration(elapsed_ms)),
    }
}

/// Hover detail for the completion badge: size, file count and root.
fn completion_detail(lang: Lang, badge: &CompletionBadge) -> String {
    match lang {
        Lang::En => format!(
            "{}  ·  {} files  ·  {}",
            human_size(badge.size),
            human_count(badge.files),
            badge.root
        ),
        Lang::ZhCn => format!(
            "{}  ·  {} 个文件  ·  {}",
            human_size(badge.size),
            human_count(badge.files),
            badge.root
        ),
    }
}

/// Approximate rendered width of `text`, using the same table `fit` uses.
fn text_width(text: &str, font_size: f32) -> f32 {
    text.chars().map(|ch| char_width(ch, font_size)).sum()
}

/// Initial status for a start path that does not exist.
pub(super) fn missing_path_status(
    lang: Lang,
    start_path: &Option<std::path::PathBuf>,
) -> Option<StatusMessage> {
    if start_path.as_ref().is_some_and(|path| !path.exists()) {
        Some(StatusMessage {
            kind: StatusKind::Error,
            text: lang
                .t(
                    "That path does not exist — pick another folder.",
                    "该路径不存在，请选择其他文件夹。",
                )
                .to_string(),
            at: Instant::now(),
        })
    } else {
        None
    }
}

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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use eframe::egui::Color32;
    use tessera::format::{human_count, human_size};
    use tessera::i18n::Lang;

    use crate::app::{StatusKind, StatusMessage};
    use crate::ui::theme::{Palette, ThemeMode};

    use super::{
        completion_companion, completion_label, status_color, status_expired, status_icon,
        STATUS_TTL,
    };

    #[test]
    fn error_keeps_the_error_colour_forever() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let palette = Palette::new(mode);
            // 8 秒之后、10 秒清理之前：Error 仍然是 error 色，不变暗。
            let aged = status_color(StatusKind::Error, Duration::from_secs(60), &palette);
            assert_eq!(aged, palette.error);
            assert_ne!(aged, palette.dim);
        }
    }

    #[test]
    fn info_and_success_dim_after_eight_seconds() {
        let palette = Palette::new(ThemeMode::Dark);
        assert_eq!(
            status_color(StatusKind::Info, Duration::from_secs(1), &palette),
            palette.text
        );
        assert_eq!(
            status_color(StatusKind::Info, Duration::from_secs(9), &palette),
            palette.dim
        );
        assert_eq!(
            status_color(StatusKind::Success, Duration::from_secs(1), &palette),
            palette.success
        );
        assert_eq!(
            status_color(StatusKind::Success, Duration::from_secs(9), &palette),
            palette.dim
        );
    }

    #[test]
    fn success_colour_is_not_the_dim_or_error_colour() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let palette = Palette::new(mode);
            assert_ne!(palette.success, palette.dim);
            assert_ne!(palette.success, palette.error);
            assert_ne!(palette.success, Color32::TRANSPARENT);
        }
    }

    #[test]
    fn icons_mark_success_and_error_only() {
        assert_eq!(status_icon(StatusKind::Info), "");
        assert_eq!(status_icon(StatusKind::Success), "✓ ");
        assert_eq!(status_icon(StatusKind::Error), "⚠ ");
    }

    #[test]
    fn error_outlives_ttl_while_info_and_success_expire() {
        let at = Instant::now();
        let after_ttl = at + STATUS_TTL + Duration::from_millis(1);
        let message = |kind| StatusMessage {
            kind,
            text: "boom".into(),
            at,
        };

        assert!(
            !status_expired(&message(StatusKind::Error), after_ttl),
            "Error 不因 TTL 过期"
        );
        assert!(
            status_expired(&message(StatusKind::Info), after_ttl),
            "Info 仍按 TTL 清理"
        );
        assert!(
            status_expired(&message(StatusKind::Success), after_ttl),
            "Success 仍按 TTL 清理"
        );
        // TTL 边界本身仍不过期（仅 Info/Success 走这条分支）。
        assert!(!status_expired(&message(StatusKind::Info), at + STATUS_TTL));
    }

    #[test]
    fn error_survives_sweep_until_next_operation_clears_it() {
        let mut app = crate::app::test_support::test_app();
        app.set_error("failed");
        app.sweep_status(Instant::now() + STATUS_TTL + Duration::from_secs(60));
        assert_eq!(
            app.status.as_ref().map(|m| m.kind),
            Some(StatusKind::Error),
            "Error 应在 sweep 后保留"
        );

        // 下一次扫描/操作主动清空；完成态徽标不受影响。
        app.set_completion(crate::app::CompletionBadge {
            elapsed_ms: 12_300,
            size: 4096,
            files: 42,
            root: "C:/data".into(),
            at: Instant::now(),
        });
        app.clear_status_message();
        assert!(app.status.is_none());
        assert!(app.completion.is_some());

        // 后续 set_status 也自然覆盖旧 Error 的语义。
        app.set_error("failed again");
        app.set_status("scanning");
        assert_eq!(app.status.as_ref().map(|m| m.kind), Some(StatusKind::Info));
    }

    #[test]
    fn completion_label_is_bilingual_and_carries_the_duration() {
        let en = completion_label(Lang::En, 12_300);
        let zh = completion_label(Lang::ZhCn, 12_300);
        assert!(en.starts_with('✓'));
        assert!(en.contains("Scan complete"), "{en}");
        assert!(zh.contains("扫描完成"), "{zh}");
        assert!(zh.contains("用时"), "{zh}");
        // 用时数字来自 human_duration，两种语言都必须带上。
        assert!(
            en.contains(&tessera::format::human_duration(12_300)),
            "{en}"
        );
        assert!(
            zh.contains(&tessera::format::human_duration(12_300)),
            "{zh}"
        );
    }

    #[test]
    fn completion_companion_avoids_duplicate_wording() {
        let badge = crate::app::CompletionBadge {
            elapsed_ms: 12_300,
            size: 908 * 1024,
            files: 122,
            root: "E:/data".into(),
            at: Instant::now(),
        };
        let success = |text: &str| StatusMessage {
            kind: StatusKind::Success,
            text: text.into(),
            at: Instant::now(),
        };

        let en = completion_companion(
            Lang::En,
            &badge,
            &success("Scanned E:/data — 908 KB in 122 files (12.3 s)"),
        )
        .expect("英文扫描完成消息应改写");
        assert_eq!(
            en,
            format!(
                "E:/data — {} / {} files",
                human_size(badge.size),
                human_count(badge.files)
            )
        );
        assert!(!en.contains("Scan complete"));
        assert!(!en.contains("✓"));

        let zh = completion_companion(
            Lang::ZhCn,
            &badge,
            &success("扫描完成 E:/data — 908 KB，122 个文件（12.3 秒）"),
        )
        .expect("中文扫描完成消息应改写");
        assert_eq!(
            zh,
            format!(
                "E:/data — {} / {} 个文件",
                human_size(badge.size),
                human_count(badge.files)
            )
        );
        assert!(!zh.contains("扫描完成"));
        assert!(!zh.contains("用时"));

        // 其它成功消息与 Info/Error 不受影响。
        assert!(completion_companion(Lang::En, &badge, &success("Report exported")).is_none());
        let info = StatusMessage {
            kind: StatusKind::Info,
            text: "Scanned E:/data — 908 KB in 122 files (12.3 s)".into(),
            at: Instant::now(),
        };
        assert!(completion_companion(Lang::En, &badge, &info).is_none());
    }

    #[test]
    fn status_setters_tag_the_right_kind() {
        let mut app = crate::app::test_support::test_app();
        app.set_status("info");
        assert_eq!(app.status.as_ref().map(|m| m.kind), Some(StatusKind::Info));
        app.set_success("done");
        assert_eq!(
            app.status.as_ref().map(|m| m.kind),
            Some(StatusKind::Success)
        );
        app.set_error("failed");
        assert_eq!(app.status.as_ref().map(|m| m.kind), Some(StatusKind::Error));
    }

    #[test]
    fn completion_survives_the_status_sweep() {
        let mut app = crate::app::test_support::test_app();
        app.set_success("Scanned");
        app.set_completion(crate::app::CompletionBadge {
            elapsed_ms: 12_300,
            size: 4096,
            files: 42,
            root: "C:/data".into(),
            at: Instant::now(),
        });

        // 10 s 清理只丢瞬时消息，常驻完成态徽标必须留下。
        app.sweep_status(Instant::now() + STATUS_TTL + Duration::from_secs(60));
        assert!(app.status.is_none(), "瞬时消息应被清理");
        assert!(app.completion.is_some(), "完成态徽标不得被 8s/10s 清理");

        // 只有显式清空（新扫描 / 打开缓存 / 恢复快照 / 取消）才会移除徽标。
        app.clear_completion();
        assert!(app.completion.is_none());
    }
}
