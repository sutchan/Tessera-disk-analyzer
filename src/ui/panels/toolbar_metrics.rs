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
/// Width of the `···` overflow-menu button in the ultra-tight tier.
pub(super) const OVERFLOW_BUTTON_WIDTH: f32 = 24.0;
/// 极窄档按钮预留：行内「打开…」与「导出 ▼」被 `···` 取代后省下的宽度。
/// 两项实测宽度（无头 egui，12.5pt）约 61.1 / 64.3，连同两处行内间距 4，
/// 减去 `···` 自身 24 与一处间距 4，共省约 101 px。
const OVERFLOW_SAVINGS: f32 = 101.0;
pub(super) const BUTTONS_WIDTH_ULTRA_TIGHT: f32 = BUTTONS_WIDTH_TIGHT - OVERFLOW_SAVINGS;

/// 顶栏左右内边距之和（`toolbar()` 的 `inner_margin`），用于把窗口宽度换算为
/// `layout()` / `toolbar_tier()` 使用的行可用宽度。
pub(super) const ROW_MARGINS: f32 = 20.0;
/// 窗口宽度低于该值时，路径框下限临时压到 [`INPUT_MIN_WIDTH_SQUEEZE`]、
/// 保持「打开…」「导出 ▼」仍在行内且不与右侧簇重叠（实测重叠起点约 667pt）。
pub(super) const SQUEEZE_WINDOW_MIN_WIDTH: f32 = 668.0;
pub(super) const SQUEEZE_MIN_WIDTH: f32 = SQUEEZE_WINDOW_MIN_WIDTH - ROW_MARGINS;
pub(super) const INPUT_MIN_WIDTH_SQUEEZE: f32 = 32.0;
/// 窗口宽度低于该值时，「打开…」「导出 ▼」收进 `···` 溢出菜单。
pub(super) const ULTRA_TIGHT_WINDOW_MIN_WIDTH: f32 = 620.0;
pub(super) const ULTRA_TIGHT_MIN_WIDTH: f32 = ULTRA_TIGHT_WINDOW_MIN_WIDTH - ROW_MARGINS;
/// 溢出菜单省下的宽度反哺路径框：极窄档下限回到 60px（比挤压档更可用）。
pub(super) const INPUT_MIN_WIDTH_ULTRA_TIGHT: f32 = 60.0;

/// Row width thresholds. `< 900` hides the brand mark and name, `< 760`
/// collapses the three view switches into a drop-down, `< 700` drops the path
/// field floor to its tightest usable width (its contents stay readable via
/// the hover tooltip).
pub(super) const BRAND_MARK_MIN_WIDTH: f32 = 1040.0;
pub(super) const BRAND_NAME_MIN_WIDTH: f32 = 900.0;
pub(super) const INLINE_VIEWS_MIN_WIDTH: f32 = 760.0;
/// 与窄窗抽屉共用同一阈值（`ui::drawer::COLLAPSE_MAX_WIDTH`）：窗口宽度 < 700
/// 会把侧栏/详情折叠为抽屉，同时路径框下限收到 [`INPUT_MIN_WIDTH_TIGHT`]。
/// `layout()` 收到的是**行可用宽度**（窗口宽减去 [`ROW_MARGINS`]），所以这里
/// 必须同步减去内边距，否则紧凑档会比抽屉唤出按钮早 20pt 生效。
pub(super) const TIGHT_MIN_WIDTH: f32 = crate::ui::drawer::COLLAPSE_MAX_WIDTH - ROW_MARGINS;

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
    /// No brand, view drop-down, and "Open…"/"Export ▼" behind a `···` menu.
    UltraTight,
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
    /// 极窄档（窗口 < 620pt）：用 `···` 溢出菜单取代行内「打开…」「导出 ▼」。
    pub overflow_actions: bool,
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
    } else if available_width >= ULTRA_TIGHT_MIN_WIDTH {
        Tier::Minimal
    } else {
        Tier::UltraTight
    }
}

pub(super) fn layout(available_width: f32) -> Layout {
    let tier = toolbar_tier(available_width);
    let tight = available_width < TIGHT_MIN_WIDTH;
    let squeeze = available_width < SQUEEZE_MIN_WIDTH;
    let ultra_tight = tier == Tier::UltraTight;
    Layout {
        tier,
        brand_mark: tier == Tier::Wide,
        brand_name: matches!(tier, Tier::Wide | Tier::Compact),
        inline_views: matches!(tier, Tier::Wide | Tier::Compact | Tier::Narrow),
        compact: tight,
        overflow_actions: ultra_tight,
        buttons_width: if ultra_tight {
            BUTTONS_WIDTH_ULTRA_TIGHT
        } else if tight {
            BUTTONS_WIDTH_TIGHT
        } else {
            BUTTONS_WIDTH
        },
        input_min_width: if ultra_tight {
            INPUT_MIN_WIDTH_ULTRA_TIGHT
        } else if squeeze {
            INPUT_MIN_WIDTH_SQUEEZE
        } else if tight {
            INPUT_MIN_WIDTH_TIGHT
        } else {
            INPUT_MIN_WIDTH
        },
    }
}

#[cfg(test)]
mod tests;
