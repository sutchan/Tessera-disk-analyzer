//! Stable geometry and width tiers for the top toolbar. Kept in one place so
//! the button reserve, the path field clamp and the narrow-window tier cannot
//! drift apart.

/// Total height of the toolbar panel.
pub(super) const HEIGHT: f32 = 46.0;
/// Width reserved for the action buttons at full tier.
pub(super) const BUTTONS_WIDTH: f32 = 450.0;
/// 窄窗档（`< TIGHT_MIN_WIDTH`）的按钮预留：多出两个抽屉唤出按钮
/// （[`DRAWER_TOGGLE_WIDTH`] × 2 + 两处间距），其余由收紧的行内间距
///（[`NARROW_SPACING`]）与更窄的视图下拉抵掉一部分。
/// 数值按实测（无头 egui 布局，见 `toolbar_row_fits_narrow_width`）调定。
pub(super) const BUTTONS_WIDTH_TIGHT: f32 = 472.0;
/// 窄窗档的行内间距：常规 7 → 4，给抽屉唤出按钮腾位置。
pub(super) const NARROW_SPACING: f32 = 4.0;
/// 视图切换下拉的宽度：常规档 / 窄窗档（窄窗档更紧凑以容纳抽屉按钮）。
pub(super) const VIEW_COMBO_WIDTH: f32 = 84.0;
pub(super) const VIEW_COMBO_WIDTH_TIGHT: f32 = 70.0;
/// Path field bounds; the lower bound keeps the input usable on narrow windows.
/// Below [`TIGHT_MIN_WIDTH`] the floor drops to [`INPUT_MIN_WIDTH_TIGHT`] and
/// the field exposes its full contents on hover instead.
pub(super) const INPUT_MIN_WIDTH: f32 = 112.0;
pub(super) const INPUT_MIN_WIDTH_TIGHT: f32 = 84.0;
pub(super) const INPUT_MAX_WIDTH: f32 = 720.0;
/// Row height shared by the path field and the primary action button.
pub(super) const ROW_HEIGHT: f32 = 24.0;
/// Width of the Scan / Stop button.
pub(super) const PRIMARY_BUTTON_WIDTH: f32 = 58.0;
/// Width of a narrow-window drawer wake button (sidebar / details).
pub(super) const DRAWER_TOGGLE_WIDTH: f32 = 24.0;

/// Row width thresholds. `< 900` hides the brand mark and name, `< 760`
/// collapses the three view switches into a drop-down, `< 700` drops the path
/// field floor to its tightest usable width (its contents stay readable via
/// the hover tooltip).
pub(super) const BRAND_MARK_MIN_WIDTH: f32 = 1040.0;
pub(super) const BRAND_NAME_MIN_WIDTH: f32 = 900.0;
pub(super) const INLINE_VIEWS_MIN_WIDTH: f32 = 760.0;
/// 与窄窗抽屉共用同一阈值（`ui::drawer::COLLAPSE_MAX_WIDTH`）：低于 700 时
/// 路径框下限收到 [`INPUT_MIN_WIDTH_TIGHT`]，同时窗口宽度 < 700 会把侧栏/详情
/// 折叠为抽屉。
pub(super) const TIGHT_MIN_WIDTH: f32 = crate::ui::drawer::COLLAPSE_MAX_WIDTH;

/// How much of the toolbar chrome fits in the current row width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tier {
    /// Brand mark + brand name, inline view switches.
    Wide,
    /// Brand name only, inline view switches.
    Compact,
    /// No brand, inline view switches.
    Narrow,
    /// No brand, view switches behind a drop-down.
    Minimal,
}

/// Everything the toolbar row needs to know before it lays out its children.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    pub tier: Tier,
    /// Show the app icon (`.ico`) left of the brand name.
    pub brand_mark: bool,
    /// Show the "Tessera" wordmark.
    pub brand_name: bool,
    /// Paint the three view switches as selectable labels instead of a drop-down.
    pub inline_views: bool,
    /// 窄窗档：收紧行内间距、视图下拉更窄、为抽屉唤出按钮留位置。
    pub compact: bool,
    /// Width to subtract from the remaining row when sizing the path field.
    pub buttons_width: f32,
    /// Lower bound for the path field.
    pub input_min_width: f32,
}

/// Classify the toolbar row by its available width. Pure, so it can be unit
/// tested without an egui context.
pub(super) fn toolbar_tier(available_width: f32) -> Tier {
    if available_width >= BRAND_MARK_MIN_WIDTH {
        Tier::Wide
    } else if available_width >= BRAND_NAME_MIN_WIDTH {
        Tier::Compact
    } else if available_width >= INLINE_VIEWS_MIN_WIDTH {
        Tier::Narrow
    } else {
        Tier::Minimal
    }
}

pub(super) fn layout(available_width: f32) -> Layout {
    let tier = toolbar_tier(available_width);
    let tight = available_width < TIGHT_MIN_WIDTH;
    Layout {
        tier,
        brand_mark: tier == Tier::Wide,
        brand_name: matches!(tier, Tier::Wide | Tier::Compact),
        inline_views: tier != Tier::Minimal,
        compact: tight,
        buttons_width: if tight {
            BUTTONS_WIDTH_TIGHT
        } else {
            BUTTONS_WIDTH
        },
        input_min_width: if tight {
            INPUT_MIN_WIDTH_TIGHT
        } else {
            INPUT_MIN_WIDTH
        },
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(toolbar_tier(520.0), Tier::Minimal);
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
}
