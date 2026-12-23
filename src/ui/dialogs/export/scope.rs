//! Scope wording for each export format.

use tessera::format::human_size;
use tessera::i18n::Lang;

use super::ExportKind;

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
