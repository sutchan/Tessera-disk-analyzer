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
