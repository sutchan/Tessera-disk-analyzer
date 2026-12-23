//! Interaction regressions for the ultra-tight overflow popup.

use super::*;

#[test]
fn overflow_menu_appears_only_below_620() {
    let ctx = egui::Context::default();
    for (screen, expect_overflow) in [(619.0_f32, true), (620.0, false), (621.0, false)] {
        let mut app = app_with_tree();
        let (_, texts) = row_frame(&ctx, screen, &mut app, None);
        let has_overflow = texts.iter().any(|(text, _)| text == "···");
        let has_inline_open = texts.iter().any(|(text, _)| text == "Open…");
        let has_inline_export = texts.iter().any(|(text, _)| text == "Export ▼");
        assert_eq!(
            has_overflow, expect_overflow,
            "screen {screen}: ··· 溢出菜单出现状态不符"
        );
        assert_eq!(
            has_inline_open, !expect_overflow,
            "screen {screen}: 行内「打开…」状态不符"
        );
        assert_eq!(
            has_inline_export, !expect_overflow,
            "screen {screen}: 行内「导出 ▼」状态不符"
        );
    }
}

#[test]
fn overflow_menu_exposes_open_and_all_three_export_entries() {
    let ctx = egui::Context::default();
    let mut app = app_with_tree();
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let overflow_at = text_center(&texts, "···").expect("··· button is painted");

    // 点击 ··· 后弹层在下一帧绘制。
    let _ = row_frame(&ctx, 560.0, &mut app, Some(overflow_at));
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    assert!(
        text_center(&texts, "Open…").is_some(),
        "溢出菜单应有「打开…」条目"
    );
    let export_at = text_center(&texts, "Export…").expect("溢出菜单应有「导出…」子入口");

    let _ = row_frame(&ctx, 560.0, &mut app, Some(export_at));
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let joined = texts
        .iter()
        .map(|(text, _)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        "JSON  ·  full tree data",
        "CSV  ·  file list",
        "HTML  ·  visual report",
    ] {
        assert!(
            joined.contains(expected),
            "导出子菜单缺少 {expected}，实际绘制：{joined}"
        );
    }
}

#[test]
fn overflow_menu_actions_reach_picker_and_export_dialog() {
    let ctx = egui::Context::default();
    let mut app = app_with_tree();
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let _ = row_frame(
        &ctx,
        560.0,
        &mut app,
        Some(text_center(&texts, "···").unwrap()),
    );
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);

    // 「打开…」条目调用 app.open_picker()。
    let _ = row_frame(
        &ctx,
        560.0,
        &mut app,
        Some(text_center(&texts, "Open…").unwrap()),
    );
    assert!(app.picker_open, "溢出菜单的「打开…」应唤起文件选择器");

    // 重新打开菜单，点「导出…」子入口里的 JSON，应打开导出对话框。
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let _ = row_frame(
        &ctx,
        560.0,
        &mut app,
        Some(text_center(&texts, "···").unwrap()),
    );
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let _ = row_frame(
        &ctx,
        560.0,
        &mut app,
        Some(text_center(&texts, "Export…").unwrap()),
    );
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let json_at = text_center(&texts, "JSON  ·  full tree data").expect("JSON 条目可见");
    let _ = row_frame(&ctx, 560.0, &mut app, Some(json_at));
    assert!(
        app.export.is_some(),
        "溢出菜单的导出条目应打开 ExportDialog"
    );
}

#[test]
fn overflow_menu_labels_are_bilingual() {
    let ctx = egui::Context::default();
    let mut app = app_with_tree();
    app.lang = tessera::i18n::Lang::ZhCn;
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    assert!(text_center(&texts, "···").is_some());

    let _ = row_frame(
        &ctx,
        560.0,
        &mut app,
        Some(text_center(&texts, "···").unwrap()),
    );
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    assert!(text_center(&texts, "打开…").is_some());
    let export_at = text_center(&texts, "导出…").expect("中文「导出…」子入口可见");

    let _ = row_frame(&ctx, 560.0, &mut app, Some(export_at));
    let (_, texts) = row_frame(&ctx, 560.0, &mut app, None);
    let joined = texts
        .iter()
        .map(|(text, _)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for expected in ["完整树数据", "文件清单", "可视化报告"] {
        assert!(joined.contains(expected), "中文导出菜单缺少 {expected}");
    }
}
