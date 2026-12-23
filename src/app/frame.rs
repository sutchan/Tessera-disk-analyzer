//! The per-frame `eframe::App` loop and its immediate helpers.

use std::time::Instant;

use eframe::egui;

use crate::ui::dialogs;
use crate::ui::panels;
use crate::ui::theme::{self, Palette};

use super::actions;
use super::status;
use super::App;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frames += 1;
        if self.applied_theme != Some(self.theme) {
            theme::apply(&ctx, self.theme);
            self.palette = Palette::new(self.theme);
            self.applied_theme = Some(self.theme);
        }
        if self.reduced_motion {
            ui.style_mut().animation_time = 0.0;
            crate::ui::motion::disable_egui_animations(&ctx);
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
        dialogs::picker(self, &ctx);
        dialogs::export(self, &ctx);
        dialogs::tag_editor(self, &ctx);
        dialogs::settings(self, &ctx);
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
