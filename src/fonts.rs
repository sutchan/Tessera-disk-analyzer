//! Fonts: the embedded brand typeface (Space Grotesk) becomes the first
//! `Proportional` face, and a best-effort system CJK font is appended behind
//! it so Chinese/Japanese/Korean folder names are not rendered as tofu.
//!
//! The CJK fallback deliberately joins **only** `Proportional`: adding it to
//! `Monospace` makes the glyph source of monospaced text depend on the
//! character, which breaks column alignment (report §2.5).

use std::sync::Arc;

use eframe::egui::epaint::text::{
    FontData, FontDefinitions, FontFamily, FontTweak, VariationCoords,
};

/// Name the brand face is registered under inside `FontDefinitions`.
const BRAND: &str = "tessera-space-grotesk";
/// Brand typeface, OFL licensed (see `assets/brand/fonts/OFL.txt`).
const BRAND_BYTES: &[u8] = include_bytes!("../assets/brand/fonts/SpaceGrotesk.ttf");
/// The bundled variable font defaults to wght=300 (Light), which turns thin at
/// UI sizes; pin it to Regular. `scale` stays at 1.0: it changes advance widths
/// and would drift away from the hand-rolled width estimates in `ui::text`.
const BRAND_WEIGHT: f32 = 400.0;

/// Installs the brand face plus a CJK fallback, if one can be found. Best
/// effort: when no system CJK font exists the UI still gets the brand face and
/// works with Latin text.
pub fn install(ctx: &eframe::egui::Context) {
    ctx.set_fonts(build(load()));
}

fn build(cjk: Option<(String, Vec<u8>, u32)>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let brand = FontData {
        tweak: FontTweak {
            coords: VariationCoords::new([(b"wght", BRAND_WEIGHT)]),
            ..FontTweak::default()
        },
        ..FontData::from_static(BRAND_BYTES)
    };
    fonts.font_data.insert(BRAND.to_owned(), Arc::new(brand));
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, BRAND.to_owned());

    if let Some((name, bytes, index)) = cjk {
        fonts.font_data.insert(
            name.clone(),
            Arc::new(FontData {
                index,
                ..FontData::from_owned(bytes)
            }),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push(name);
    }
    fonts
}

fn load() -> Option<(String, Vec<u8>, u32)> {
    if let Ok(custom) = std::env::var("TESSERA_FONT") {
        let index = std::env::var("TESSERA_FONT_INDEX")
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        if let Ok(bytes) = std::fs::read(&custom) {
            return Some(("tessera-custom".to_string(), bytes, index));
        }
    }

    for (label, path, index) in candidates() {
        if let Ok(bytes) = std::fs::read(&path) {
            if bytes.len() >= 4096 {
                return Some((label.to_string(), bytes, index));
            }
        }
    }
    None
}

mod candidates;

use candidates::candidates;

#[cfg(test)]
mod tests;
