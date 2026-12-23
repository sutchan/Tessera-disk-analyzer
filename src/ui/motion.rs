//! Reduced-motion preference (WCAG 2.3.3) and static scan-progress visuals.
//!
//! Windows reads `SPI_GETCLIENTAREAANIMATION`, macOS reads the System Settings
//! `reduceMotion` flag, and Unix desktops honour common env vars plus GNOME's
//! `enable-animations`. `TESSERA_REDUCE_MOTION=1|0` overrides all of them.

/// Parse an explicit boolean override such as `TESSERA_REDUCE_MOTION`.
/// `1/true/yes/on` → `Some(true)`, `0/false/no/off` → `Some(false)`.
pub fn env_override(raw: Option<&str>) -> Option<bool> {
    match raw?.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// True when the OS or an explicit override asks to reduce motion.
pub fn prefers_reduced_motion() -> bool {
    if let Some(override_value) =
        env_override(std::env::var("TESSERA_REDUCE_MOTION").ok().as_deref())
    {
        return override_value;
    }
    os_prefers_reduced_motion()
}

/// Zero out egui's global `Style::animation_time` so popups, menus and
/// collapsibles open instantly instead of fading.
pub fn disable_egui_animations(ctx: &eframe::egui::Context) {
    for theme in [eframe::egui::Theme::Dark, eframe::egui::Theme::Light] {
        ctx.style_mut_of(theme, |style| style.animation_time = 0.0);
    }
}

#[cfg(target_os = "windows")]
fn os_prefers_reduced_motion() -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(
            ui_action: u32,
            ui_param: u32,
            pv_param: *mut c_void,
            win_ini: u32,
        ) -> i32;
    }
    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    let mut enabled: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast::<c_void>(),
            0,
        )
    };
    ok != 0 && enabled == 0
}

#[cfg(target_os = "macos")]
fn os_prefers_reduced_motion() -> bool {
    std::process::Command::new("defaults")
        .args(["read", "com.apple.universalaccess", "reduceMotion"])
        .output()
        .ok()
        .is_some_and(|out| String::from_utf8_lossy(&out.stdout).trim() == "1")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn os_prefers_reduced_motion() -> bool {
    if env_override(std::env::var("GTK_ENABLE_ANIMATIONS").ok().as_deref()) == Some(false)
        || env_override(std::env::var("MOZ_REDUCE_MOTION").ok().as_deref()) == Some(true)
    {
        return true;
    }
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
        .ok()
        .is_some_and(|out| String::from_utf8_lossy(&out.stdout).trim() == "false")
}

#[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
fn os_prefers_reduced_motion() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_parses_common_spellings() {
        for val in ["1", "true", "TRUE", " yes ", "on"] {
            assert_eq!(env_override(Some(val)), Some(true), "{val}");
        }
        for val in ["0", "false", "no", "OFF"] {
            assert_eq!(env_override(Some(val)), Some(false), "{val}");
        }
        assert_eq!(env_override(None), None);
        assert_eq!(env_override(Some("maybe")), None);
    }

    #[test]
    fn disable_egui_animations_zeroes_both_themes() {
        let ctx = eframe::egui::Context::default();
        disable_egui_animations(&ctx);
        assert_eq!(ctx.style_of(eframe::egui::Theme::Dark).animation_time, 0.0);
        assert_eq!(ctx.style_of(eframe::egui::Theme::Light).animation_time, 0.0);
    }

    #[test]
    fn reduced_motion_swaps_spinner_for_static_dot() {
        use eframe::egui::{self, Shape};

        fn painted_texts(reduced: bool) -> Vec<String> {
            let ctx = egui::Context::default();
            let mut app = crate::app::test_support::test_app();
            app.reduced_motion = reduced;
            crate::ui::theme::apply(&ctx, crate::ui::theme::ThemeMode::Dark);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                ..Default::default()
            };
            crate::fonts::install(&ctx);
            let mut output = egui::FullOutput::default();
            // Area 首帧只做 sizing（不可见），第二帧才绘制。
            for _ in 0..2 {
                output = ctx.run_pass(input.clone(), |ctx| app.draw_scan_progress(ctx));
                output.textures_delta.clear();
            }
            fn walk(shape: &Shape, out: &mut Vec<String>) {
                match shape {
                    Shape::Text(text) => out.push(text.galley.text().to_string()),
                    Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
                    _ => {}
                }
            }
            let mut out = Vec::new();
            for clipped in &output.shapes {
                walk(&clipped.shape, &mut out);
            }
            out
        }

        assert!(painted_texts(true).iter().any(|t| t == "●"));
        assert!(!painted_texts(false).iter().any(|t| t == "●"));
    }
}
