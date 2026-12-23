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
