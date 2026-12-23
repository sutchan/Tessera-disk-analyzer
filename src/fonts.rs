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

#[cfg(target_os = "windows")]
fn candidates() -> Vec<(&'static str, String, u32)> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let font_dir = format!("{windir}\\Fonts");
    [
        "msyh.ttc",
        "msyhl.ttc",
        "Deng.ttf",
        "simhei.ttf",
        "simsun.ttc",
    ]
    .into_iter()
    .map(|file| ("windows-cjk", format!("{font_dir}\\{file}"), 0))
    .collect()
}

#[cfg(target_os = "macos")]
fn candidates() -> Vec<(&'static str, String, u32)> {
    [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
    ]
    .into_iter()
    .map(|path| ("macos-cjk", path.to_string(), 0))
    .collect()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn candidates() -> Vec<(&'static str, String, u32)> {
    [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
        "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
    ]
    .into_iter()
    .map(|path| ("linux-cjk", path.to_string(), 0))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_cjk() -> (String, Vec<u8>, u32) {
        ("test-cjk-fallback".to_owned(), vec![0u8; 8192], 0)
    }

    #[test]
    fn brand_face_leads_the_proportional_family() {
        let fonts = build(None);
        let proportional = &fonts.families[&FontFamily::Proportional];
        assert_eq!(proportional.first().map(String::as_str), Some(BRAND));
        assert!(fonts.font_data.contains_key(BRAND));
    }

    #[test]
    fn brand_face_is_installed_even_without_a_cjk_font() {
        let fonts = build(None);
        assert_eq!(
            fonts.font_data.len(),
            FontDefinitions::default().font_data.len() + 1
        );
        assert!(
            !fonts.families[&FontFamily::Proportional].contains(&"test-cjk-fallback".to_owned()),
            "no CJK fallback was supplied"
        );
    }

    #[test]
    fn cjk_fallback_is_appended_only_to_proportional() {
        let defaults = FontDefinitions::default();
        let fonts = build(Some(fake_cjk()));
        let proportional = &fonts.families[&FontFamily::Proportional];
        assert_eq!(
            proportional.first().map(String::as_str),
            Some(BRAND),
            "brand face must stay first"
        );
        assert_eq!(
            proportional.last().map(String::as_str),
            Some("test-cjk-fallback")
        );
        assert_eq!(
            fonts.families[&FontFamily::Monospace],
            defaults.families[&FontFamily::Monospace],
            "CJK fallback must stay out of Monospace"
        );
    }

    #[test]
    fn embedded_brand_face_is_a_regular_weight_variable_font() {
        let data = FontData {
            tweak: FontTweak {
                coords: VariationCoords::new([(b"wght", BRAND_WEIGHT)]),
                ..FontTweak::default()
            },
            ..FontData::from_static(BRAND_BYTES)
        };
        assert!(BRAND_BYTES.len() > 100_000, "embedded TTF looks truncated");
        let axes = data.variation_axes();
        let weight = axes
            .iter()
            .find(|axis| axis.range.min < BRAND_WEIGHT && BRAND_WEIGHT < axis.range.max)
            .expect("brand font exposes a weight axis covering 400");
        assert_eq!(
            weight.default, 300.0,
            "file default is Light, pinned in build()"
        );
        assert_eq!(data.tweak.coords.as_ref().len(), 1);
        assert_eq!(
            data.tweak.scale, 1.0,
            "scale stays neutral for text metrics"
        );
    }
}
