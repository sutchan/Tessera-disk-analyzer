//! Tab bodies for the settings window.

use eframe::egui::{self, RichText};

use tessera::i18n::Lang;

use crate::app::Settings;
use crate::ui::theme::{Palette, ThemeMode};

mod about;
mod interface;

pub(super) use about::about;
pub(super) use interface::interface;

pub(super) fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(13.5).strong());
    ui.add_space(3.0);
}

pub(super) fn general(ui: &mut egui::Ui, draft: &mut Settings, lang: Lang, _palette: Palette) {
    title(ui, lang.t("Appearance", "外观"));
    ui.horizontal(|ui| {
        ui.label(lang.t("Language", "语言"));
        egui::ComboBox::from_id_salt("settings-language")
            .selected_text(draft.lang.label())
            .show_ui(ui, |ui| {
                for choice in Lang::ALL {
                    ui.selectable_value(&mut draft.lang, choice, choice.label());
                }
            });
        ui.add_space(12.0);
        ui.label(lang.t("Theme", "主题"));
        egui::ComboBox::from_id_salt("settings-theme")
            .selected_text(draft.theme.label(draft.lang))
            .show_ui(ui, |ui| {
                for choice in ThemeMode::ALL {
                    ui.selectable_value(&mut draft.theme, choice, choice.label(draft.lang));
                }
            });
    });
    // 即时保存/即时生效说明统一放在对话框底部（见 settings.rs），避免重复。
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    title(ui, lang.t("Startup", "启动"));
    // Explicit IDs keep the settings controls addressable even when their
    // localized labels change between languages.
    ui.push_id("settings-restore-last", |ui| {
        ui.checkbox(
            &mut draft.restore_last,
            lang.t("Restore the last scan on launch", "启动时恢复上次扫描"),
        )
        .on_hover_text(lang.t(
            "Uses the local snapshot when no folder was passed on the command line.",
            "命令行未指定路径时，读取本地快照恢复上次扫描。",
        ));
    });
}

pub(super) fn scan(ui: &mut egui::Ui, draft: &mut Settings, lang: Lang, palette: Palette) {
    title(ui, lang.t("Scan behavior", "扫描行为"));
    #[cfg(windows)]
    ui.push_id("settings-streams", |ui| {
        ui.checkbox(
            &mut draft.streams,
            lang.t("Count NTFS alternate data streams", "统计 NTFS 备用数据流"),
        )
        .on_hover_text(lang.t(
            "Slower: reads every file's named streams as well as its size.",
            "较慢：除文件大小外还会读取每个文件的命名数据流。",
        ));
    });
    ui.push_id("settings-skip-hidden", |ui| {
        ui.checkbox(
            &mut draft.skip_hidden,
            lang.t("Skip dot-prefixed entries", "跳过以点开头的项目"),
        )
        .on_hover_text(lang.t(
            "Only names starting with a dot; this is not the Windows hidden attribute.",
            "仅指名称以点开头的条目，不是 Windows 的隐藏属性。",
        ));
    });
    ui.horizontal(|ui| {
        ui.label(lang.t("Scanner threads", "扫描线程"));
        ui.push_id("settings-threads", |ui| {
            ui.add(
                egui::DragValue::new(&mut draft.threads)
                    .range(0..=64)
                    .speed(1.0),
            );
        });
        if draft.threads == 0 {
            ui.label(
                RichText::new(lang.t("Auto (logical CPUs)", "自动（逻辑 CPU 数）"))
                    .size(10.5)
                    .color(palette.dim),
            );
        }
    });
    ui.label(
        RichText::new(lang.t(
            "Scan options take effect on the next scan; zero threads means one per logical CPU.",
            "扫描选项从下一次扫描开始生效；线程为 0 时按逻辑 CPU 数自动分配。",
        ))
        .size(10.5)
        .color(palette.dim),
    );
}
