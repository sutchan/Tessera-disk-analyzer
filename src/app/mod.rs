//! Application state and the egui update loop.

use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;

use crate::ui::panels;
use crate::ui::theme::{self, Palette};

mod actions;
mod core;
mod frame_cache;
mod help;
mod nav;
mod scan;
mod session;
mod settings;
mod state;
mod status;
mod tag_actions;
mod ui;
mod volumes;

pub use core::App;
pub use settings::Settings;
pub use state::{DiskInfo, LayoutKey, View, ViewLayout};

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
            .with_min_inner_size([880.0, 560.0])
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frames += 1;
        if self.applied_theme != Some(self.theme) {
            theme::apply(&ctx, self.theme);
            self.palette = Palette::new(self.theme);
            self.applied_theme = Some(self.theme);
        }

        self.poll_scanner(&ctx);
        self.poll_snapshot();
        if let Some(path) = self.pending_scan.take() {
            self.start_scan(&ctx, path);
        }
        self.handle_dropped_files(&ctx);
        self.handle_keys(&ctx);

        self.draw_toolbar(ui);
        if self.settings.show_sidebar {
            self.draw_sidebar(ui);
        }
        if self.settings.show_details {
            self.draw_details(ui);
        }
        self.draw_status(ui);
        self.draw_center(ui);

        self.picker.set_lang(self.lang);
        crate::ui::dialogs::picker(self, &ctx);
        crate::ui::dialogs::export(self, &ctx);
        crate::ui::dialogs::tag_editor(self, &ctx);
        crate::ui::dialogs::settings(self, &ctx);
        self.draw_help(&ctx);
        self.draw_overlays(&ctx);
        self.handle_shot(&ctx);

        if self
            .status
            .as_ref()
            .map(|(_, at)| at.elapsed() > Duration::from_secs(10))
            .unwrap_or(false)
        {
            self.status = None;
        }
    }
}

impl App {
    pub(crate) fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        panels::toolbar(self, ui);
    }

    pub(crate) fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        panels::sidebar(self, ui);
    }

    pub(crate) fn draw_details(&mut self, ui: &mut egui::Ui) {
        panels::details(self, ui);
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
