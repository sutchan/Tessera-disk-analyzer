//! Geometry regressions for the toolbar row at narrow window widths.

use super::*;

#[test]
fn narrow_row_still_fits_with_the_drawer_toggles() {
    // 抽屉在下探到 700 pt 以下后出现，并和侧栏/详情按钮一起挤在这行里。
    // 余量必须非负：否则抽屉唤出按钮会压在视图下拉上。
    for screen in [699.0_f32, 690.0, 680.0] {
        let mut app = app_with_tree();
        let slack = row_slack(screen, &mut app);
        assert!(
            slack >= 0.0,
            "screen {screen}: 顶栏右侧簇与左侧控件重叠 {:.1} px",
            -slack
        );
    }
}

#[test]
fn ultra_tight_row_never_overlaps_down_to_540() {
    // 620–667 行内保留「打开…」「导出 ▼」，靠路径框临时下限避免重叠；
    // <620 换成 ··· 溢出菜单，路径框下限回升，一路到 540 仍不重叠。
    for screen in [
        680.0_f32, 670.0, 668.0, 667.0, 660.0, 640.0, 621.0, 620.0, 619.0, 610.0, 600.0, 580.0,
        560.0, 540.0,
    ] {
        for with_tree in [true, false] {
            let mut app = if with_tree {
                app_with_tree()
            } else {
                crate::app::test_support::test_app()
            };
            let slack = row_slack(screen, &mut app);
            assert!(
                slack >= 0.0,
                "screen {screen} (tree={with_tree}): 顶栏右侧簇与左侧控件重叠 {:.1} px",
                -slack
            );
        }
    }
}

#[test]
fn drawer_toggles_only_enter_the_row_in_narrow_windows() {
    let mut wide = app_with_tree();
    let wide_slack = row_slack(1400.0, &mut wide);
    let mut wide_no_panels = app_with_tree();
    wide_no_panels.settings.show_sidebar = false;
    wide_no_panels.settings.show_details = false;
    let wide_no_panels_slack = row_slack(1400.0, &mut wide_no_panels);
    assert!(
        (wide_slack - wide_no_panels_slack).abs() < 0.5,
        "宽窗不出现抽屉唤出按钮：{wide_slack} vs {wide_no_panels_slack}"
    );

    // 窄窗：两个唤出按钮（含行内间距）确实占进了这一行。
    let mut narrow = app_with_tree();
    let narrow_slack = row_slack(690.0, &mut narrow);
    let mut narrow_no_panels = app_with_tree();
    narrow_no_panels.settings.show_sidebar = false;
    narrow_no_panels.settings.show_details = false;
    let narrow_no_panels_slack = row_slack(690.0, &mut narrow_no_panels);
    let expected = 2.0 * (m::DRAWER_TOGGLE_WIDTH + m::NARROW_SPACING);
    assert!(
        (narrow_no_panels_slack - narrow_slack - expected).abs() < 1.0,
        "两个唤出按钮应占 {expected} px，实际差 {:.1} px（{narrow_no_panels_slack} vs {narrow_slack}）",
        narrow_no_panels_slack - narrow_slack
    );
}

/// 详情没有扫描结果时不提供唤出按钮（常驻模式同样是空白面板），
/// 侧栏只要用户设置显示就仍在（卷/标签/缓存不依赖树）。
#[test]
fn details_toggle_needs_a_tree_but_the_sidebar_one_does_not() {
    let mut with_tree = app_with_tree();
    let mut empty = crate::app::test_support::test_app();
    let with_tree_slack = row_slack(690.0, &mut with_tree);
    let empty_slack = row_slack(690.0, &mut empty);
    let one_button = m::DRAWER_TOGGLE_WIDTH + m::NARROW_SPACING;
    assert!(
        (empty_slack - with_tree_slack - one_button).abs() < 1.0,
        "空状态应少一个详情按钮（{:.1} px）：{empty_slack} vs {with_tree_slack}",
        empty_slack - with_tree_slack
    );
}
