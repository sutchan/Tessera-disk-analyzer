//! Inline view-layout switches (wide tier) and their stable semantic ids.

use eframe::egui::{self, RichText};

use crate::app::{App, ViewLayout};

pub(super) fn inline_views(app: &mut App, ui: &mut egui::Ui) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for variant in ViewLayout::ALL {
            let selected = app.layout == variant;
            if ui
                .push_id(view_layout_id(variant), |ui| {
                    ui.selectable_label(selected, RichText::new(variant.label()).size(11.0))
                })
                .inner
                .on_hover_text(variant.description(app.lang))
                .clicked()
            {
                app.set_layout(variant);
            }
        }
    });
}

/// 视图切换按钮的稳定语义 ID：不随语言、视图数量或枚举顺序变化。
fn view_layout_id(variant: ViewLayout) -> &'static str {
    match variant {
        ViewLayout::One => "toolbar-view-layout-single",
        ViewLayout::Two => "toolbar-view-layout-dual",
        ViewLayout::Quad => "toolbar-view-layout-grid",
    }
}
