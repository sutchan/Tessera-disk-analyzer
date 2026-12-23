//! Toolbar-only controls: the volume switch chip and the large settings button.

use std::path::PathBuf;

use eframe::egui::{self, RichText, Stroke};

use crate::app::App;

pub(super) fn submit_path(app: &mut App) {
    let text = app.path_input.trim().to_string();
    if text.is_empty() {
        app.set_status(app.lang.t(
            "Type a folder or a file to scan first.",
            "请先输入要扫描的文件夹或文件。",
        ));
        return;
    }
    app.request_scan(PathBuf::from(text));
}

pub(super) fn volume_switch(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let lang = app.lang;
    let label = format!("{}  ▼", app.current_volume_label());
    let response = ui
        .push_id("toolbar-volume", |ui| {
            ui.add_sized(
                [86.0, 26.0],
                egui::Button::new(RichText::new(label).size(12.5).strong())
                    .fill(palette.panel_alt)
                    .stroke(Stroke::new(1.0, palette.border)),
            )
        })
        .inner
        .on_hover_text(lang.t(
            "Click: choose a volume · Double-click: scan the next volume",
            "单击：选择磁盘卷 · 双击：扫描下一个磁盘卷",
        ));

    let mut open = app.volume_menu_open;
    if response.double_clicked() {
        open = false;
        app.cycle_volume();
    } else if response.clicked() {
        open = !open;
    }

    let disks = app.disks.clone();
    // ✓ follows the effective selection (explicit click wins over the derived
    // current volume), matching the sidebar's accent outline.
    let selected_index = app.effective_volume_index();
    let palette = app.palette;
    let mut chosen = None;
    let mut scan_selected = false;
    let mut refresh = false;
    egui::Popup::from_response(&response)
        .id(egui::Id::unique("toolbar-volume-popup"))
        .open_bool(&mut open)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_min_width(238.0);
            ui.label(
                RichText::new(lang.t("Disk volumes", "磁盘卷"))
                    .size(13.0)
                    .strong(),
            );
            ui.add_space(2.0);
            if disks.is_empty() {
                ui.label(
                    RichText::new(lang.t(
                        "No volumes reported. Try refreshing.",
                        "未获取到磁盘卷，可尝试刷新。",
                    ))
                    .color(palette.dim),
                );
            }
            for (index, disk) in disks.iter().enumerate() {
                let selected = selected_index == Some(index);
                let text = format!(
                    "{}{}    {}",
                    if selected { "✓ " } else { "" },
                    disk.mount_label(),
                    tessera::format::human_size(disk.free)
                );
                if ui
                    .push_id(("toolbar-volume-entry", &disk.mount), |ui| {
                        ui.selectable_label(selected, text)
                    })
                    .inner
                    .clicked()
                {
                    chosen = Some(index);
                }
            }
            ui.separator();
            // Single click in the list only selects; an explicit button starts
            // the scan so the popup matches "select first, scan on demand".
            if ui
                .push_id("toolbar-volume-scan", |ui| {
                    ui.add_enabled(
                        !disks.is_empty(),
                        egui::Button::new(lang.t("Scan selected volume", "扫描所选磁盘卷")),
                    )
                })
                .inner
                .on_hover_text(lang.t(
                    "Start scanning the volume marked ✓",
                    "开始扫描标记为 ✓ 的磁盘卷",
                ))
                .clicked()
            {
                scan_selected = true;
            }
            if ui
                .push_id("toolbar-volume-refresh", |ui| {
                    ui.button(lang.t("Refresh volumes", "刷新磁盘卷"))
                })
                .inner
                .clicked()
            {
                refresh = true;
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new(lang.t(
                    "Double-click the chip to scan the next volume.",
                    "双击左上角按钮，直接扫描下一个磁盘卷。",
                ))
                .size(10.5)
                .color(palette.dim),
            );
        });

    app.volume_menu_open = open;
    if refresh {
        app.refresh_disks();
    }
    if let Some(index) = chosen {
        app.select_volume(index);
    }
    if scan_selected {
        app.scan_selected_volume();
    }
}

pub(super) fn settings_button(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let lang = app.lang;
    let response = ui
        .push_id("toolbar-settings", |ui| {
            ui.add_sized(
                [92.0, 28.0],
                egui::Button::new(
                    RichText::new(lang.t("Settings", "设置"))
                        .size(13.5)
                        .strong()
                        .color(palette.text),
                )
                .fill(palette.accent_soft)
                .stroke(Stroke::new(1.0, palette.accent)),
            )
        })
        .inner
        .on_hover_text(lang.t(
            "Language, scanning, panels and About",
            "语言、扫描、界面面板与关于",
        ));
    if response.clicked() {
        app.settings_open = true;
    }
}

pub(super) fn help_icon(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let response = ui
        .push_id("toolbar-help", |ui| {
            ui.add_sized(
                [28.0, 28.0],
                egui::Button::new(RichText::new("?").size(13.0).strong().color(palette.dim))
                    .fill(palette.panel_alt)
                    .stroke(Stroke::new(1.0, palette.border)),
            )
        })
        .inner
        .on_hover_text(app.lang.t("Keyboard shortcuts", "快捷键帮助"));
    if response.clicked() {
        app.help_open = true;
    }
}
