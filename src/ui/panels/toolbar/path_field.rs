//! Hover fallback for the squeezed toolbar path field.

use crate::ui::text::text_width;

/// 路径框收缩后显示不下的路径，悬停可看全文。
pub(super) fn path_hover_text(
    path: &str,
    field_width: f32,
    lang: tessera::i18n::Lang,
) -> Option<String> {
    if path.is_empty() || text_fits(path, field_width, 12.5) {
        return None;
    }
    Some(format!(
        "{path}\n{}",
        lang.t("Hover to read the full path", "悬停查看完整路径")
    ))
}

pub(super) fn text_fits(text: &str, width: f32, font_size: f32) -> bool {
    text_width(text, font_size) + 12.0 <= width
}
