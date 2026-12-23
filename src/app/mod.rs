//! Application state and the egui update loop.

use std::path::PathBuf;
use std::time::Instant;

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
#[cfg(test)]
pub(crate) mod test_support;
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
        // 预览期的标签命中按 500 ms 窗口落地，最多一次全量 O(N×T) 重算。
        self.flush_preview_tags(Instant::now());
        if let Some(path) = self.pending_scan.take() {
            // 新扫描是“下一次操作”：先清掉超时也不消失的 Error，再写入新状态。
            self.clear_status_message();
            self.start_scan(&ctx, path);
        }
        self.handle_dropped_files(&ctx);
        // 窄窗（窗口宽度 < 700 pt）下侧栏/详情折叠为覆盖式抽屉。折叠只是运行时
        // 行为：`settings.show_sidebar` / `show_details` 保持原样，拉宽窗口即恢复。
        // 用 content_rect（整窗安全内容区）而不是面板可用宽度：面板自己会占宽。
        let narrow = crate::ui::drawer::should_collapse(ctx.content_rect().width());
        self.normalize_drawers(narrow);
        self.close_drawer_on_escape(&ctx, narrow);
        self.handle_keys(&ctx);

        self.draw_toolbar(ui);
        // 窄窗且抽屉未唤出时不画面板：既不占 SidePanel 宽度，也不挤压中央树图。
        if self.settings.show_sidebar && (!narrow || self.sidebar_drawer_open) {
            self.draw_sidebar(ui);
        }
        if self.settings.show_details && (!narrow || self.details_drawer_open) {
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

        self.sweep_status(Instant::now());
    }
}

impl App {
    /// Drops Info/Success messages once they are older than `STATUS_TTL`.
    /// Errors are exempt and stay until the next operation clears them.
    ///
    /// Only `status` is swept: `completion` is the persistent "this tree is a
    /// finished scan" badge and must outlive the message it came with.
    pub(crate) fn sweep_status(&mut self, now: Instant) {
        if self
            .status
            .as_ref()
            .is_some_and(|message| status::status_expired(message, now))
        {
            self.status = None;
        }
    }
}

impl App {
    /// 抽屉打开时 Esc 先收抽屉：消费按键，避免 `handle_keys` 同时把它当成
    /// "返回上一级"（`go_up`）。有模态对话框（设置/帮助/标签/导出/选择器）
    /// 时让对话框先关，与 `escape_action` 的层级顺序一致。
    pub(crate) fn close_drawer_on_escape(&mut self, ctx: &egui::Context, narrow: bool) {
        if !narrow || !self.drawer_open() {
            return;
        }
        let dialog_open = !matches!(
            actions::escape_action(
                self.help_open,
                self.settings_open,
                self.tag_dialog.is_some(),
                self.export.is_some(),
                self.picker_open,
            ),
            actions::EscapeAction::GoUp
        );
        if dialog_open {
            return;
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.close_drawers();
        }
    }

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

#[cfg(test)]
mod tests {
    use eframe::egui;

    use super::test_support::test_app;
    use super::Settings;

    fn escape_pressed() -> egui::RawInput {
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn widening_the_window_clears_the_drawers_but_not_the_settings() {
        let mut app = test_app();
        app.sidebar_drawer_open = true;
        app.details_drawer_open = true;

        app.normalize_drawers(true);
        assert!(app.sidebar_drawer_open && app.details_drawer_open);
        assert_eq!(app.settings, Settings::default(), "抽屉状态不写回设置");

        // 窗口拉宽：抽屉状态清零，回到常驻面板；用户设置原样保留。
        app.normalize_drawers(false);
        assert!(!app.sidebar_drawer_open);
        assert!(!app.details_drawer_open);
        assert!(app.settings.show_sidebar && app.settings.show_details);
    }

    #[test]
    fn panels_hidden_in_the_settings_never_keep_a_drawer() {
        let mut app = test_app();
        app.settings.show_sidebar = false;
        app.sidebar_drawer_open = true;
        app.details_drawer_open = true;

        app.normalize_drawers(true);
        assert!(!app.sidebar_drawer_open, "设置里隐藏的侧栏不该留抽屉开关");
        assert!(app.details_drawer_open, "设置里仍显示的详情不受影响");
    }

    #[test]
    fn drawer_flags_are_runtime_only() {
        // 抽屉开关只活在 App 上：切换它不改变持久化的面板可见性设置。
        let mut app = test_app();
        let before = app.settings;
        app.sidebar_drawer_open = true;
        app.details_drawer_open = true;
        assert_eq!(app.settings, before);
        assert!(app.drawer_open());
        app.close_drawers();
        assert!(!app.drawer_open());
        assert_eq!(app.settings, before);
    }

    #[test]
    fn escape_closes_an_open_drawer() {
        let ctx = egui::Context::default();
        let mut app = test_app();
        app.sidebar_drawer_open = true;

        let mut output = ctx.run_ui(escape_pressed(), |_ui| {
            app.close_drawer_on_escape(&ctx, true);
        });
        output.textures_delta.clear();
        assert!(!app.drawer_open(), "Esc 应先把抽屉收起");
    }

    #[test]
    fn escape_leaves_the_drawer_alone_under_a_dialog_or_a_wide_window() {
        let ctx = egui::Context::default();

        // 有模态对话框时让对话框先关（与 escape_action 的层级顺序一致）。
        let mut app = test_app();
        app.sidebar_drawer_open = true;
        app.settings_open = true;
        let mut output = ctx.run_ui(escape_pressed(), |_ui| {
            app.close_drawer_on_escape(&ctx, true);
        });
        output.textures_delta.clear();
        assert!(app.drawer_open(), "对话框打开时抽屉不抢 Esc");

        // 宽窗下抽屉本就不该存在，也不该消费 Esc（留给 go_up）。
        let mut app = test_app();
        app.sidebar_drawer_open = true;
        let mut output = ctx.run_ui(escape_pressed(), |_ui| {
            app.close_drawer_on_escape(&ctx, false);
        });
        output.textures_delta.clear();
        assert!(app.drawer_open(), "宽窗不走抽屉分支");
    }
}
