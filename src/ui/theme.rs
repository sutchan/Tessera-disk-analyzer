//! Colors and egui style. Two hand-tuned palettes, no theme file.

use eframe::egui::{self, Color32, Stroke};
use tessera::i18n::Lang;
use tessera::model::{category_index, Category};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 2] = [ThemeMode::Dark, ThemeMode::Light];

    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "dark" => Some(ThemeMode::Dark),
            "light" => Some(ThemeMode::Light),
            _ => None,
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            ThemeMode::Dark => lang.t("Dark", "深色"),
            ThemeMode::Light => lang.t("Light", "浅色"),
        }
    }

    pub fn toggle_label(self, lang: Lang) -> &'static str {
        match self {
            ThemeMode::Dark => lang.t("Light theme", "浅色主题"),
            ThemeMode::Light => lang.t("Dark theme", "深色主题"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    /// Shared success/completion colour (status bar badge, sidebar summary).
    pub success: Color32,
    pub dir_fill: Color32,
    pub dir_header: Color32,
    pub dir_empty: Color32,
    pub hover_fill: Color32,
    pub hover_stroke: Color32,
    pub selected: Color32,
    pub error: Color32,
    categories: [Color32; 9],
}

impl Palette {
    pub fn new(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                canvas: rgb(0x10, 0x13, 0x18),
                panel: rgb(0x17, 0x1c, 0x24),
                panel_alt: rgb(0x1f, 0x25, 0x30),
                border: rgb(0x2a, 0x33, 0x41),
                text: rgb(0xe7, 0xeb, 0xf2),
                dim: rgb(0x94, 0xa1, 0xb4),
                accent: rgb(0x4f, 0x8c, 0xff),
                accent_soft: rgb(0x24, 0x35, 0x52),
                success: rgb(0x4c, 0xc3, 0x8a),
                dir_fill: rgb(0x1d, 0x24, 0x2d),
                dir_header: rgb(0x2b, 0x35, 0x42),
                dir_empty: rgb(0x16, 0x1b, 0x22),
                hover_fill: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x2c),
                hover_stroke: rgb(0xff, 0xd7, 0x8a),
                selected: rgb(0xff, 0xc2, 0x4b),
                error: rgb(0xf0, 0x6a, 0x6a),
                categories: [
                    rgb(0xd9, 0xa4, 0x41), // images
                    rgb(0x8b, 0x6c, 0xf0), // video
                    rgb(0x2f, 0xb3, 0xa6), // audio
                    rgb(0xd9, 0x64, 0x6d), // archives
                    rgb(0x4a, 0xa3, 0xe8), // code
                    rgb(0x7f, 0xb4, 0x6b), // documents
                    rgb(0x43, 0xb1, 0xc4), // data
                    rgb(0xcf, 0x8a, 0x4f), // programs
                    rgb(0x6f, 0x7c, 0x8f), // other
                ],
            },
            ThemeMode::Light => Self {
                canvas: rgb(0xf2, 0xf4, 0xf7),
                panel: rgb(0xff, 0xff, 0xff),
                panel_alt: rgb(0xf7, 0xf9, 0xfc),
                border: rgb(0xd8, 0xde, 0xe8),
                text: rgb(0x16, 0x20, 0x2e),
                dim: rgb(0x5a, 0x66, 0x78),
                accent: rgb(0x25, 0x63, 0xeb),
                accent_soft: rgb(0xdd, 0xe9, 0xff),
                success: rgb(0x11, 0x7a, 0x43),
                dir_fill: rgb(0xee, 0xf1, 0xf5),
                dir_header: rgb(0xdf, 0xe6, 0xef),
                dir_empty: rgb(0xf8, 0xfa, 0xfc),
                hover_fill: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x60),
                hover_stroke: rgb(0xd4, 0x8a, 0x12),
                selected: rgb(0xd9, 0x77, 0x06),
                error: rgb(0xc0, 0x39, 0x2b),
                categories: [
                    rgb(0xd9, 0x9a, 0x2b), // images
                    rgb(0x6b, 0x4f, 0xd8), // video
                    rgb(0x11, 0x8a, 0x80), // audio
                    rgb(0xcc, 0x4b, 0x55), // archives
                    rgb(0x1f, 0x7a, 0xc0), // code
                    rgb(0x4f, 0x8a, 0x3d), // documents
                    rgb(0x12, 0x8a, 0x9c), // data
                    rgb(0xb0, 0x6a, 0x2f), // programs
                    rgb(0x7b, 0x87, 0x98), // other
                ],
            },
        }
    }

    pub fn category(&self, category: Category) -> Color32 {
        self.categories[category_index(category)]
    }

    /// Readable text on top of an arbitrary tile color.
    pub fn on_color(&self, background: Color32) -> Color32 {
        let luminance = 0.2126 * background.r() as f32
            + 0.7152 * background.g() as f32
            + 0.0722 * background.b() as f32;
        if luminance > 140.0 {
            rgb(0x14, 0x18, 0x1e)
        } else {
            rgb(0xf2, 0xf5, 0xf9)
        }
    }
}

pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    let palette = Palette::new(mode);
    ctx.set_theme(match mode {
        ThemeMode::Dark => egui::ThemePreference::Dark,
        ThemeMode::Light => egui::ThemePreference::Light,
    });
    let mut visuals = match mode {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.panel;
    visuals.faint_bg_color = palette.panel_alt;
    visuals.extreme_bg_color = palette.canvas;
    visuals.override_text_color = Some(palette.text);
    visuals.window_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.bg_fill = palette.panel_alt;
    visuals.widgets.inactive.weak_bg_fill = palette.panel_alt;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.hovered.bg_fill = palette.accent_soft;
    visuals.widgets.hovered.weak_bg_fill = palette.accent_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.active.bg_fill = palette.accent;
    visuals.widgets.active.weak_bg_fill = palette.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.selection.bg_fill = palette.accent;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(7.0, 5.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style.spacing.indent = 14.0;
    });
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::{rgb, Palette, ThemeMode};

    #[test]
    fn palette_success_uses_the_theme_tuned_values() {
        assert_eq!(Palette::new(ThemeMode::Dark).success, rgb(0x4c, 0xc3, 0x8a));
        assert_eq!(
            Palette::new(ThemeMode::Light).success,
            rgb(0x11, 0x7a, 0x43)
        );
    }

    #[test]
    fn palette_success_is_distinct_from_error_and_dim() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let palette = Palette::new(mode);
            assert_ne!(palette.success, palette.error);
            assert_ne!(palette.success, palette.dim);
        }
    }
}
