//! Stable geometry for the top toolbar. Kept in one place so the button
//! reserve and the path field clamp cannot drift apart.

/// Total height of the toolbar panel.
pub(super) const HEIGHT: f32 = 46.0;
/// Minimum usable width before the brand mark is hidden.
pub(super) const FULL_BRAND_MIN_WIDTH: f32 = 1040.0;
/// Width reserved for the action buttons when sizing the path field.
pub(super) const BUTTONS_WIDTH: f32 = 450.0;
/// Path field bounds; the lower bound keeps the input usable on narrow windows.
pub(super) const INPUT_MIN_WIDTH: f32 = 112.0;
pub(super) const INPUT_MAX_WIDTH: f32 = 720.0;
/// Row height shared by the path field and the primary action button.
pub(super) const ROW_HEIGHT: f32 = 24.0;
/// Width of the Scan / Stop button.
pub(super) const PRIMARY_BUTTON_WIDTH: f32 = 58.0;
