use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::app::App;
use crate::ui::text::fit;

use super::model::MAX_PICKER_DIRS;

pub fn picker(app: &mut App, ctx: &egui::Context) {
    if !app.picker_open {
        return;
    }
    let palette = app.palette;
    let lang = app.lang;
    let disks = app.disks.clone();
    let mut open = true;
    let mut close_requested = false;
    let mut chosen: Option<PathBuf> = None;
    let mut navigate: Option<PathBuf> = None;
    let mut scan_current = false;

    egui::Window::new(lang.t("Choose a folder", "选择文件夹"))
        .id(egui::Id::unique("dialog-folder-picker"))
        .open(&mut open)
        .resizable(true)
        .collapsible(false)
        .default_size([640.0, 540.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(lang.t("Volumes", "磁盘卷"))
                        .size(11.0)
                        .color(palette.dim),
                );
                for disk in &disks {
                    if ui
                        .push_id(("picker-volume", &disk.mount), |ui| {
                            ui.small_button(&disk.label)
                        })
                        .inner
                        .on_hover_text(format!(
                            "{} {} {}",
                            tessera::format::human_size(disk.free),
                            lang.t("free of", "可用，共"),
                            tessera::format::human_size(disk.total)
                        ))
                        .clicked()
                    {
                        navigate = Some(disk.mount.clone());
                    }
                }
            });
            ui.separator();

            ui.horizontal(|ui| {
                if ui
                    .push_id("picker-up", |ui| ui.small_button(lang.t("Up", "上级")))
                    .inner
                    .clicked()
                {
                    app.picker.up();
                }
                let response = ui.add_sized(
                    [(ui.available_width() - 70.0).max(160.0), 24.0],
                    egui::TextEdit::singleline(&mut app.picker.input)
                        .id_salt("picker-path-input")
                        .margin(egui::Margin::symmetric(6, 4)),
                );
                if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    navigate = Some(PathBuf::from(app.picker.input.trim()));
                }
                if ui
                    .push_id("picker-go", |ui| ui.button(lang.t("Go", "前往")))
                    .inner
                    .clicked()
                {
                    navigate = Some(PathBuf::from(app.picker.input.trim()));
                }
            });

            if let Some(error) = &app.picker.error {
                ui.label(RichText::new(error).size(11.0).color(palette.error));
            }

            ui.add_space(4.0);
            egui::Frame::NONE
                .fill(palette.canvas)
                .corner_radius(4)
                .inner_margin(4.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("picker-entries-scroll")
                        .auto_shrink([false; 2])
                        .max_height((ui.available_height() - 52.0).max(120.0))
                        .show(ui, |ui| {
                            if app.picker.entries.is_empty() {
                                ui.label(
                                    RichText::new(
                                        lang.t("No sub-folders here.", "这里没有子文件夹。"),
                                    )
                                    .size(11.0)
                                    .color(palette.dim),
                                );
                            }
                            let mut clicked_entry: Option<PathBuf> = None;
                            for entry in &app.picker.entries {
                                let label = format!(
                                    "  {}",
                                    fit(&entry.name, ui.available_width() - 20.0, 11.5)
                                );
                                if ui
                                    .push_id(("picker-entry", &entry.path), |ui| {
                                        ui.selectable_label(false, label)
                                    })
                                    .inner
                                    .clicked()
                                {
                                    clicked_entry = Some(entry.path.clone());
                                }
                            }
                            if app.picker.truncated {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {MAX_PICKER_DIRS} {}",
                                        lang.t("Showing the first", "仅显示前"),
                                        lang.t("sub-folders.", "个子文件夹。")
                                    ))
                                    .size(10.0)
                                    .color(palette.dim),
                                );
                            }
                            if let Some(path) = clicked_entry {
                                app.picker.go(path);
                            }
                        });
                });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(fit(&app.picker.cwd.display().to_string(), 330.0, 10.5))
                        .size(10.5)
                        .color(palette.dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .push_id("picker-scan-current", |ui| {
                            ui.button(
                                RichText::new(lang.t("Scan this folder", "扫描此文件夹")).strong(),
                            )
                        })
                        .inner
                        .clicked()
                    {
                        scan_current = true;
                    }
                    if ui
                        .push_id("picker-cancel", |ui| ui.button(lang.t("Cancel", "取消")))
                        .inner
                        .clicked()
                    {
                        close_requested = true;
                    }
                });
            });
        });

    if let Some(path) = navigate {
        app.picker.go(path);
    }
    if close_requested {
        open = false;
    }
    if scan_current {
        chosen = Some(app.picker.cwd.clone());
    }
    if let Some(path) = chosen {
        app.picker_open = false;
        app.request_scan(path);
        return;
    }
    app.picker_open = open;
}
