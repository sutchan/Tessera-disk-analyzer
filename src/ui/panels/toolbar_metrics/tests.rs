use super::*;

#[test]
fn tiers_follow_the_width_thresholds() {
    assert_eq!(toolbar_tier(1600.0), Tier::Wide);
    assert_eq!(toolbar_tier(BRAND_MARK_MIN_WIDTH), Tier::Wide);
    assert_eq!(toolbar_tier(BRAND_MARK_MIN_WIDTH - 1.0), Tier::Compact);
    assert_eq!(toolbar_tier(BRAND_NAME_MIN_WIDTH), Tier::Compact);
    assert_eq!(toolbar_tier(BRAND_NAME_MIN_WIDTH - 1.0), Tier::Narrow);
    assert_eq!(toolbar_tier(INLINE_VIEWS_MIN_WIDTH), Tier::Narrow);
    assert_eq!(toolbar_tier(INLINE_VIEWS_MIN_WIDTH - 1.0), Tier::Minimal);
    assert_eq!(toolbar_tier(ULTRA_TIGHT_MIN_WIDTH), Tier::Minimal);
    assert_eq!(toolbar_tier(ULTRA_TIGHT_MIN_WIDTH - 1.0), Tier::UltraTight);
    assert_eq!(toolbar_tier(520.0), Tier::UltraTight);
}

#[test]
fn brand_disappears_before_the_view_switches_collapse() {
    let wide = layout(1200.0);
    assert!(wide.brand_mark && wide.brand_name && wide.inline_views);

    let compact = layout(950.0);
    assert!(!compact.brand_mark && compact.brand_name && compact.inline_views);

    let narrow = layout(820.0);
    assert!(
        !narrow.brand_mark && !narrow.brand_name,
        "below 900 the brand is gone entirely"
    );
    assert!(narrow.inline_views, "view switches stay inline until 760");

    let minimal = layout(700.0);
    assert!(!minimal.brand_name && !minimal.inline_views);
    assert_eq!(minimal.buttons_width, BUTTONS_WIDTH);
    assert_eq!(minimal.input_min_width, INPUT_MIN_WIDTH);
}

#[test]
fn tight_windows_shrink_the_path_field_floor() {
    let tight = layout(TIGHT_MIN_WIDTH - 1.0);
    assert_eq!(tight.input_min_width, INPUT_MIN_WIDTH_TIGHT);
    assert!(tight.input_min_width < INPUT_MIN_WIDTH);
    // 窄窗档的按钮预留更大：抽屉唤出按钮加入同一行，多出的宽度由收紧的
    // 行内间距和更窄的视图下拉抵掉一部分，剩下的从路径框里出。
    assert!(tight.compact);
    assert_eq!(tight.buttons_width, BUTTONS_WIDTH_TIGHT);
    let volume_chip = 86.0;
    let margins = 20.0;
    let needed = volume_chip + tight.input_min_width + tight.buttons_width + margins;
    assert!(needed <= 700.0, "row needs {needed} px at 700 px available");
}

#[test]
fn compact_only_kicks_in_below_the_tight_threshold() {
    let normal = layout(TIGHT_MIN_WIDTH);
    assert!(!normal.compact);
    assert_eq!(normal.buttons_width, BUTTONS_WIDTH);

    let tight = layout(TIGHT_MIN_WIDTH - 1.0);
    assert!(tight.compact);
    // 窄窗档：抽屉唤出按钮进了同一行 ⇒ 按钮预留变大、路径框下限变小。
    // 多出的一半宽度由收紧的行内间距与更窄的视图下拉抵掉，余下的从路径框出。
    assert!(tight.buttons_width > normal.buttons_width);
    assert!(tight.input_min_width < normal.input_min_width);
    let toggles = 2.0 * (DRAWER_TOGGLE_WIDTH + NARROW_SPACING);
    assert!(
        tight.buttons_width - normal.buttons_width <= toggles,
        "窄窗留出的额外宽度不该超过两个唤出按钮本身"
    );
}

/// 窗口宽 619 / 620 / 621 的三档边界：只有 619 出现 ··· 溢出菜单。
#[test]
fn ultra_tight_boundary_619_620_621() {
    let below = layout(619.0 - ROW_MARGINS);
    let at = layout(620.0 - ROW_MARGINS);
    let above = layout(621.0 - ROW_MARGINS);
    assert!(below.overflow_actions, "619pt 应启用 ··· 溢出菜单");
    assert!(!at.overflow_actions, "620pt 不应出现 ··· 溢出菜单");
    assert!(!above.overflow_actions, "621pt 不应出现 ··· 溢出菜单");
    assert_eq!(below.tier, Tier::UltraTight);
    assert_eq!(at.tier, Tier::Minimal);
    assert_eq!(above.tier, Tier::Minimal);
    assert_eq!(below.buttons_width, BUTTONS_WIDTH_ULTRA_TIGHT);
    assert_eq!(at.buttons_width, BUTTONS_WIDTH_TIGHT);
    assert_eq!(at.input_min_width, INPUT_MIN_WIDTH_SQUEEZE);
    assert_eq!(above.input_min_width, INPUT_MIN_WIDTH_SQUEEZE);
}

/// 620–667pt 行内仍保留「打开…」「导出 ▼」，靠路径框临时下限消化重叠。
#[test]
fn squeeze_band_keeps_inline_actions_without_overflow() {
    for screen in [620.0_f32, 640.0, 667.0, 668.0] {
        let l = layout(screen - ROW_MARGINS);
        assert!(!l.overflow_actions, "screen {screen}: 不该出现 ···");
        assert_eq!(l.buttons_width, BUTTONS_WIDTH_TIGHT);
        assert_eq!(
            l.input_min_width,
            if screen < SQUEEZE_WINDOW_MIN_WIDTH {
                INPUT_MIN_WIDTH_SQUEEZE
            } else {
                INPUT_MIN_WIDTH_TIGHT
            }
        );
    }
}

#[test]
fn ultra_tight_overflow_frees_width_for_the_path_field() {
    let ultra = layout(ULTRA_TIGHT_MIN_WIDTH - 1.0 - ROW_MARGINS);
    let squeezed = layout(SQUEEZE_MIN_WIDTH - 1.0);
    assert!(ultra.buttons_width < squeezed.buttons_width);
    assert!(ultra.input_min_width > squeezed.input_min_width);
    assert_eq!(ultra.buttons_width, BUTTONS_WIDTH_ULTRA_TIGHT);
    assert_eq!(ultra.input_min_width, INPUT_MIN_WIDTH_ULTRA_TIGHT);
}

#[test]
fn path_field_never_exceeds_its_maximum() {
    let wide = layout(4000.0);
    let field = (4000.0 - wide.buttons_width).clamp(wide.input_min_width, INPUT_MAX_WIDTH);
    assert_eq!(field, INPUT_MAX_WIDTH);

    let narrow = layout(820.0);
    let field = (620.0 - narrow.buttons_width).clamp(narrow.input_min_width, INPUT_MAX_WIDTH);
    assert!(
        field > narrow.input_min_width,
        "normally sized narrow field"
    );
}

#[test]
fn compact_tier_matches_the_drawer_collapse_window_width() {
    // 抽屉按窗口宽度 (< 700) 判定；layout() 收到的是行可用宽度（窗口 - 20）。
    // 两者必须落在同一个窗口宽度上，避免 700..720 有紧凑档却没有唤出按钮。
    let collapse_window = crate::ui::drawer::COLLAPSE_MAX_WIDTH;
    assert!(!layout(collapse_window - ROW_MARGINS).compact);
    assert!(layout(collapse_window - ROW_MARGINS - 1.0).compact);
    assert!(crate::ui::drawer::should_collapse(collapse_window - 1.0));
    assert!(!crate::ui::drawer::should_collapse(collapse_window));
    assert_eq!(TIGHT_MIN_WIDTH + ROW_MARGINS, collapse_window);
}
