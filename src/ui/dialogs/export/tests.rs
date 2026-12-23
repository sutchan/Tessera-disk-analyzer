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
