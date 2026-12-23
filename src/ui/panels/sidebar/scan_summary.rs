use eframe::egui::{self, RichText, Sense};

use tessera::format::{human_count, human_duration, human_size, percent};
use tessera::model::Category;

use crate::ui::text::fit;

use super::SidebarData;

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData) {
    let palette = data.palette;
    let Some(info) = data.summary.as_ref() else {
        ui.label(
            RichText::new(data.lang.t(
                "No scan yet. Pick a volume above, drop a folder on the window, or use Open…",
                "还没有扫描。请从上方选择磁盘卷、把文件夹拖进窗口，或使用“打开…”。",
            ))
            .size(11.0)
            .color(palette.dim),
        );
        return;
    };
    ui.label(
        RichText::new(data.lang.t("Current scan", "当前扫描"))
            .strong()
            .size(13.0),
    );
    ui.label(
        RichText::new(fit(&info.root, 230.0, 10.5))
            .size(10.5)
            .color(palette.dim),
    );
    if info.preview {
        ui.label(
            RichText::new(
                data.lang
                    .t("Live preview · scanning", "实时预览 · 正在扫描"),
            )
            .size(10.5)
            .color(palette.accent),
        );
    } else if let Some(elapsed_ms) = info.completion_ms {
        // 与状态栏完成态徽标呼应：只在一次真实扫描成功后出现，不随年龄变暗。
        ui.push_id("sidebar-completion-badge", |ui| {
            ui.label(
                RichText::new(fit(
                    &crate::app::completion_label(data.lang, elapsed_ms),
                    228.0,
                    10.5,
                ))
                .size(10.5)
                .strong()
                .color(data.success),
            );
        });
    }
    ui.add_space(3.0);
    ui.label(
        RichText::new(human_size(info.size))
            .size(22.0)
            .strong()
            .color(palette.text),
    );
    let stats = match data.lang {
        tessera::i18n::Lang::En => format!(
            "{} files in {} folders · {}",
            human_count(info.files),
            human_count(info.dirs),
            human_duration(info.elapsed_ms)
        ),
        tessera::i18n::Lang::ZhCn => format!(
            "{} 个文件，{} 个文件夹 · {}",
            human_count(info.files),
            human_count(info.dirs),
            human_duration(info.elapsed_ms)
        ),
    };
    ui.label(RichText::new(stats).size(11.0).color(palette.dim));
    if info.cancelled {
        ui.label(
            RichText::new(data.lang.t("partial scan", "部分扫描"))
                .size(10.5)
                .color(palette.error),
        );
    }
    if info.errors > 0 || info.links > 0 {
        let issues = match data.lang {
            tessera::i18n::Lang::En => format!(
                "{} unreadable · {} symlinks skipped",
                info.errors, info.links
            ),
            tessera::i18n::Lang::ZhCn => format!(
                "{} 项无法读取 · {} 个符号链接已跳过",
                info.errors, info.links
            ),
        };
        ui.label(RichText::new(issues).size(10.5).color(palette.dim));
    }
    if info.ads > 0 {
        let ads = match data.lang {
            tessera::i18n::Lang::En => {
                format!("{} ADS streams · {}", info.ads, human_size(info.ads_bytes))
            }
            tessera::i18n::Lang::ZhCn => {
                format!("{} 个数据流 · {}", info.ads, human_size(info.ads_bytes))
            }
        };
        ui.label(RichText::new(ads).size(10.5).color(palette.dim));
    }

    ui.add_space(8.0);
    ui.label(
        RichText::new(data.lang.t("File types", "文件类型"))
            .strong()
            .size(13.0),
    );
    let total = info.size.max(1);
    for (index, category) in Category::ALL.iter().enumerate() {
        let bytes = info.totals[index];
        if bytes == 0 {
            continue;
        }
        ui.horizontal(|ui| {
            let (swatch, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
            ui.painter()
                .rect_filled(swatch, 2.0, palette.category(*category));
            ui.label(RichText::new(category.label_for(data.lang)).size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}  {}", human_size(bytes), percent(bytes, total)))
                        .size(10.0)
                        .color(palette.dim),
                );
            });
        });
    }
}
