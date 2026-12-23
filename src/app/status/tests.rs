//! Status colour / expiry / setter tests.

use std::time::{Duration, Instant};

use eframe::egui::Color32;
use tessera::i18n::Lang;

use crate::app::{StatusKind, StatusMessage};
use crate::ui::theme::{Palette, ThemeMode};

use super::{completion_label, status_color, status_expired, status_icon, STATUS_TTL};

mod completion;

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
