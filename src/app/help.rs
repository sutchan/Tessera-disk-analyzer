use super::*;

#[cfg(feature = "screenshot")]
use std::path::Path;
/// `Duration` 不再由父模块的 glob 提供（`app/mod.rs` 的清理改用 `Instant`），
/// 截图轮询的节流需要显式引入。
#[cfg(feature = "screenshot")]
use std::time::Duration;

use eframe::egui::{self, RichText};

impl App {
    pub(crate) fn draw_help(&mut self, ctx: &egui::Context) {
        if !self.help_open {
            return;
        }
        let palette = self.palette;
        let lang = self.lang;
        let mut open = true;
        egui::Window::new(format!(
            "{} {}",
            lang.t("About", "关于"),
            tessera::APP_NAME
        ))
        .id(egui::Id::unique("dialog-about"))
        .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(lang.t(
                        tessera::APP_TAGLINE,
                        "看清磁盘空间去了哪里。",
                    ))
                    .size(15.0)
                    .strong()
                    .color(palette.accent),
                );
                ui.label(
                    RichText::new(lang.t(
                        "A cross-platform disk space treemap: every rectangle is a file or folder, \
                         its area proportional to the bytes it holds.",
                        "跨平台磁盘空间树图：每个矩形代表一个文件或文件夹，面积与占用字节成正比。",
                    ))
                    .size(12.0)
                    .color(palette.dim),
                );
                ui.add_space(10.0);
                ui.label(RichText::new(lang.t("Mouse", "鼠标")).strong());
                ui.label(lang.t(
                    "Single click selects · double-click a folder to zoom in · double-click a \
                     volume to scan it · hover for details",
                    "单击选中 · 双击文件夹放大 · 双击磁盘卷扫描 · 悬停查看详情",
                ));
                ui.label(RichText::new(lang.t("Keyboard", "键盘")).strong());
                ui.label(lang.t(
                    "Esc: close the topmost dialog, or go up one level · Backspace: up one level · \
                     F5: rescan · Ctrl+O: choose a folder · \
                     Ctrl+1 / Ctrl+2 / Ctrl+4: one, two or four views",
                    "Esc：关闭最上层浮层，否则返回上一级 · Backspace：返回上一级 · F5：重新扫描 · \
                     Ctrl+O：选择文件夹 · Ctrl+1 / Ctrl+2 / Ctrl+4：一、二、四视图",
                ));
                ui.add_space(10.0);
                ui.label(RichText::new(lang.t("Filters", "过滤")).strong());
                ui.label(
                    RichText::new(
                        ">10mb   ≥ 10 MB\n<1kb    ≤ 1 KB\n*.mp4   only MP4 files\ntype:video,audio\nname:cache",
                    )
                    .monospace()
                    .size(11.5),
                );
                ui.add_space(10.0);
                ui.label(RichText::new(lang.t("Color tags", "颜色标签")).strong());
                ui.label(lang.t(
                    "Add a tag with a filter rule: matching files take its color, folders get a \
                     colored strip when tagged content lives inside. Saved to the platform \
                     config folder.",
                    "为过滤规则添加标签：命中的文件会带上颜色；文件夹内有命中内容时底部显示色条。\
                     标签保存在平台的配置目录。",
                ));
                ui.add_space(10.0);
                ui.label(
                    RichText::new(lang.t(
                        "Symlinks are never followed; unreadable entries are counted, not fatal. \
                         Reports are written locally, nothing leaves this machine.",
                        "不会跟随符号链接；无法读取的条目只计数，不中断扫描。报告全部写在本地，\
                         数据不会离开这台机器。",
                    ))
                    .size(11.0)
                    .color(palette.dim),
                );
            });
        self.help_open = open;
    }

    #[cfg(feature = "screenshot")]
    pub(crate) fn handle_shot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        if shot.done.load(std::sync::atomic::Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !shot.requested && self.frames > 12 && self.tree.is_some() {
            shot.requested = true;
            let path = shot.path.clone();
            let done = shot.done.clone();
            ctx.request_screenshot(move |image| {
                match save_png(&image, &path) {
                    Ok(()) => eprintln!("screenshot written to {}", path.display()),
                    Err(err) => eprintln!("screenshot failed: {err}"),
                }
                done.store(true, std::sync::atomic::Ordering::SeqCst);
            });
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }

    #[cfg(not(feature = "screenshot"))]
    pub(crate) fn handle_shot(&mut self, _ctx: &egui::Context) {}
}

#[cfg(feature = "screenshot")]
fn save_png(image: &egui::ColorImage, path: &Path) -> std::io::Result<()> {
    // egui 0.38 起分辨率由 size 字段改为 resolution() 方法，pixels 改为私有并提供 as_raw()。
    let [width, height] = image.resolution();
    let buffer = image::RgbaImage::from_raw(width as u32, height as u32, image.as_raw().to_vec())
        .ok_or_else(|| std::io::Error::other("screenshot buffer size mismatch"))?;
    buffer
        .save(path)
        .map_err(|err| std::io::Error::other(err.to_string()))
}
