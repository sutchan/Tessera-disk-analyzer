use eframe::egui::{self, RichText};

use tessera::format::{human_count, human_size};

use crate::ui::text::{fit, shorten};
use crate::ui::treemap_view::packed;

use super::DetailsData;

/// Returns the requested OS file-manager action when a button was pressed.
pub(super) fn show(
    ui: &mut egui::Ui,
    data: &DetailsData,
) -> Option<crate::app::FileManagerAction> {
    let palette = data.palette;
    ui.label(
        RichText::new(shorten(&data.focus_name, 34))
            .strong()
            .size(15.0)
            .color(palette.text),
    );
    ui.label(
        RichText::new(fit(&data.focus_path, 245.0, 10.0))
            .size(10.0)
            .color(palette.dim),
    );
    ui.add_space(4.0);
    let counts = match data.lang {
        tessera::i18n::Lang::En => format!(
            "{}  ·  {} files  ·  {} folders",
            human_size(data.focus_size),
            human_count(data.focus_files),
            human_count(data.focus_dirs)
        ),
        tessera::i18n::Lang::ZhCn => format!(
            "{}  ·  {} 个文件  ·  {} 个文件夹",
            human_size(data.focus_size),
            human_count(data.focus_files),
            human_count(data.focus_dirs)
        ),
    };
    ui.label(RichText::new(counts).size(11.0).color(palette.dim));
    if data.focus_streams > 0 {
        let ads = if data.lang == tessera::i18n::Lang::En {
            format!(
                "{} ADS streams · {}",
                data.focus_streams,
                human_size(data.focus_stream_bytes)
            )
        } else {
            format!(
                "{} 个数据流 · {}",
                data.focus_streams,
                human_size(data.focus_stream_bytes)
            )
        };
        ui.label(RichText::new(ads).size(10.5).color(palette.dim));
    }
    if data.focus_tags != 0 {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (index, (label, color)) in data.tag_list.iter().enumerate() {
                if data.focus_tags & (1 << index) == 0 {
                    continue;
                }
                ui.label(
                    RichText::new(format!("● {label}"))
                        .size(10.5)
                        .color(packed(*color)),
                );
            }
        });
    }

    let mut action = None;
    ui.add_space(5.0);
    ui.horizontal(|ui| {
        if ui
            .push_id("details-reveal", |ui| {
                ui.small_button(data.lang.t("Reveal", "定位"))
            })
            .inner
            .on_hover_text(data.lang.t(
                "Select this item in the system file manager",
                "在系统文件管理器中选中此项",
            ))
            .clicked()
        {
            action = Some(crate::app::FileManagerAction::Select);
        }
        if ui
            .push_id("details-open-folder", |ui| {
                ui.small_button(data.lang.t("Open folder", "打开文件夹"))
            })
            .inner
            .on_hover_text(data.lang.t("Open the containing folder", "打开所在文件夹"))
            .clicked()
        {
            action = Some(crate::app::FileManagerAction::OpenContainer);
        }
    });
    action
}
