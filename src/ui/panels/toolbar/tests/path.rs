//! Path-field hover fallback regressions.

use super::*;

#[test]
fn short_paths_need_no_tooltip() {
    assert!(path_hover_text("C:\\Users", 200.0, tessera::i18n::Lang::En).is_none());
    assert!(path_hover_text("", 40.0, tessera::i18n::Lang::ZhCn).is_none());
}

#[test]
fn squeezed_paths_expose_their_full_text_on_hover() {
    let path = "C:\\Users\\someone\\Documents\\very-long-project-folder\\build\\output";
    let hint = path_hover_text(path, 84.0, tessera::i18n::Lang::En)
        .expect("a clipped path keeps a tooltip");
    assert!(hint.starts_with(path), "tooltip was: {hint}");
    assert!(hint.contains("full path"), "tooltip was: {hint}");

    let zh = path_hover_text(path, 84.0, tessera::i18n::Lang::ZhCn).unwrap();
    assert!(zh.contains("悬停查看完整路径"), "tooltip was: {zh}");
}

#[test]
fn cjk_paths_are_measured_as_square_glyphs() {
    let path = "C:\\用户\\文档\\很长的文件夹名字\\项目\\输出结果\\最终版本";
    assert!(
        !text_fits(path, 120.0, 12.5),
        "12 CJK glyphs do not fit 120 px"
    );
    assert!(text_fits("C:\\a", 120.0, 12.5));
}
