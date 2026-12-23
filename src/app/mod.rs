//! Application state and the egui update loop.

use std::path::PathBuf;

use eframe::egui;

mod actions;
mod core;
mod frame;
mod frame_cache;
mod help;
mod nav;
mod scan;
mod session;
mod settings;
mod state;
mod status;
mod tag_actions;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
mod ui;
mod volumes;

pub use core::App;
pub use core::{CompletionBadge, StatusKind, StatusMessage};
pub use settings::Settings;
pub use state::{DiskInfo, LayoutKey, View, ViewLayout};

/// Text/colour helpers shared with the sidebar so both surfaces show the same
/// completion wording. `success_color` is retained for the sidebar (outside
/// this change's file domain); the status bar itself reads `palette.success`.
pub(crate) use status::{completion_label, success_color};

/// Which OS file-manager operation a details-panel button requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileManagerAction {
    Select,
    OpenContainer,
}

pub fn run(
    start_path: Option<PathBuf>,
    shot_path: Option<PathBuf>,
    views: usize,
) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            // 与 UltraTight 档硬下限（约 538pt）配套：允许真机缩到 540pt，触发溢出菜单与抽屉。
            .with_min_inner_size([540.0, 360.0])
            .with_icon(std::sync::Arc::new(app_icon()))
            .with_title(format!("{} — {}", tessera::APP_NAME, tessera::APP_TAGLINE)),
        ..Default::default()
    };

    let start = start_path.clone();
    eframe::run_native(
        tessera::APP_NAME,
        options,
        Box::new(
            move |cc| -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
                Ok(Box::new(App::new(
                    cc,
                    start.clone(),
                    shot_path.clone(),
                    views,
                )))
            },
        ),
    )
}

fn app_icon() -> egui::IconData {
    const RGBA: &[u8] = include_bytes!("../../assets/brand/tessera-icon-64.rgba");
    const _: () = assert!(RGBA.len() == 64 * 64 * 4);
    egui::IconData {
        rgba: RGBA.to_vec(),
        width: 64,
        height: 64,
    }
}

pub fn home_dir() -> PathBuf {
    if let Ok(value) = std::env::var("HOME") {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    if let Ok(value) = std::env::var("USERPROFILE") {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
