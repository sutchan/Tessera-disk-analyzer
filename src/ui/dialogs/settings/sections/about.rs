//! About tab: version, project links, local paths and shortcuts.

use eframe::egui::{self, RichText};

use tessera::i18n::Lang;

use crate::app::Settings;
use crate::ui::theme::Palette;

use super::title;

pub(crate) fn about(ui: &mut egui::Ui, lang: Lang, palette: Palette) {
    ui.label(
        RichText::new(format!(
            "{} v{}",
            tessera::APP_NAME,
            env!("CARGO_PKG_VERSION")
        ))
        .size(18.0)
        .strong()
        .color(palette.accent),
    );
    ui.label(
        RichText::new(lang.t(tessera::APP_TAGLINE, "看清磁盘空间去了哪里。"))
            .size(13.5)
            .strong(),
    );
    ui.label(
        RichText::new(lang.t(
            "A cross-platform disk space treemap: every rectangle is a file or folder, its area proportional to the bytes it holds.",
            "跨平台磁盘空间树图：每个矩形代表一个文件或文件夹，面积与占用字节成正比。",
        ))
        .size(11.5)
        .color(palette.dim),
    );

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    egui::Grid::new("settings-about-links")
        .num_columns(2)
        .spacing([14.0, 6.0])
        .show(ui, |ui| {
            ui.label(lang.t("License", "许可证"));
            ui.label("MIT");
            ui.end_row();
            ui.label(lang.t("Repository", "仓库"));
            ui.hyperlink_to(
                "github.com/sutchan/tessera-disk-analyzer",
                "https://github.com/sutchan/tessera-disk-analyzer",
            );
            ui.end_row();
            ui.label(lang.t("Releases", "发布页"));
            ui.hyperlink_to(
                "github.com/sutchan/tessera-disk-analyzer/releases",
                "https://github.com/sutchan/tessera-disk-analyzer/releases",
            );
            ui.end_row();
        });

    ui.add_space(8.0);
    title(ui, lang.t("Local files", "本地文件"));
    ui.label(
        RichText::new(lang.t("Settings", "设置"))
            .size(10.5)
            .color(palette.dim),
    );
    // 路径走 proportional：CJK 回退只装在 Proportional 族里（见 fonts.rs），
    // 用 monospace 会让中文用户名下的路径变成方框。
    ui.add(
        egui::Label::new(RichText::new(Settings::path().display().to_string()).size(10.5)).wrap(),
    );
    ui.label(
        RichText::new(lang.t("Snapshot", "快照"))
            .size(10.5)
            .color(palette.dim),
    );
    ui.add(
        egui::Label::new(
            RichText::new(tessera::cache::default_path().display().to_string()).size(10.5),
        )
        .wrap(),
    );

    ui.add_space(8.0);
    title(ui, lang.t("Shortcuts", "快捷键"));
    ui.label(lang.t(
        "Backspace / Esc: up one level · F5: rescan · Ctrl+O: choose a folder · Ctrl+1 / Ctrl+2 / Ctrl+4: view count",
        "Backspace / Esc：返回上一级 · F5：重新扫描 · Ctrl+O：选择文件夹 · Ctrl+1 / Ctrl+2 / Ctrl+4：切换视图数量",
    ));
    ui.label(
        RichText::new(lang.t(
            "Symlinks are never followed. Reports stay on this machine.",
            "不会跟随符号链接；报告只写在本机。",
        ))
        .size(10.5)
        .color(palette.dim),
    );
}
