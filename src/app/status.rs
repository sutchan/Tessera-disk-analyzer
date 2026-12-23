//! Status-bar wording, colours and expiry rules.

use std::time::{Duration, Instant};

use eframe::egui::Color32;

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;

use crate::ui::theme::{Palette, ThemeMode};

use super::{CompletionBadge, StatusKind, StatusMessage};

mod draw;
#[cfg(test)]
mod tests;

/// Status-bar font size; shared by `fit` so the budget math stays in sync.
pub(super) const STATUS_FONT: f32 = 11.5;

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

/// When the persistent badge already says `✓ Scan complete · duration`, the
/// transient scan-success message should only add path and figures: showing
/// "✓ 扫描完成 …" twice reads as a duplicate. Other Success messages (export,
/// tag edits, …) keep their original wording. The text comes from the badge's
/// own data, so no string surgery on the apply.rs message is needed.
pub(super) fn completion_companion(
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
