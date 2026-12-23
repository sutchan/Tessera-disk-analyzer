use eframe::egui::{self, RichText, Sense};

use crate::ui::text::fit;
use crate::ui::treemap_view::packed;

use super::{SidebarActions, SidebarData};

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    let palette = data.palette;
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(data.lang.t("Color tags", "颜色标签"))
                .strong()
                .size(13.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{}/{}", data.tags.len(), tessera::tags::MAX_TAGS))
                    .size(10.0)
                    .color(palette.dim),
            );
        });
    });
    if data.tags.is_empty() {
        ui.label(
            RichText::new(data.lang.t(
                "No tags yet — add one to paint matches.",
                "还没有标签 — 添加一个，让命中的文件带上颜色。",
            ))
            .size(10.5)
            .color(palette.dim),
        );
    }
    for (index, tag) in data.tags.iter().enumerate() {
        ui.horizontal(|ui| {
            let (swatch, _) = ui.allocate_exact_size(egui::vec2(9.0, 9.0), Sense::hover());
            ui.painter().rect_filled(swatch, 2.0, packed(tag.color));
            ui.label(RichText::new(&tag.label).size(11.0))
                .on_hover_text(format!("{} {}", data.lang.t("Rule:", "规则："), tag.rule()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .push_id(("sidebar-tag-remove", &tag.label), |ui| {
                        ui.small_button("×")
                    })
                    .inner
                    .on_hover_text(data.lang.t("Remove tag", "删除标签"))
                    .clicked()
                {
                    actions.remove_tag = Some(index);
                }
            });
        });
        ui.label(
            RichText::new(fit(&format!("  {}", tag.rule()), 215.0, 9.5))
                .size(9.5)
                .color(palette.dim),
        );
    }
    if !data.tags_full
        && ui
            .push_id("sidebar-tag-add", |ui| {
                ui.small_button(data.lang.t("+ Add tag", "+ 添加标签"))
            })
            .inner
            .clicked()
    {
        actions.add_tag = true;
    }
}
