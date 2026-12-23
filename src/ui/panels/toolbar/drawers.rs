//! Narrow-window toolbar variants: drawer wake buttons and the view combo box.

use eframe::egui::{self, RichText};

use crate::app::{App, ViewLayout};
use crate::ui::theme::Palette;

use super::m;

/// 窄窗（窗口宽度 < 700 pt）下，被折叠的面板在工具栏留一个唤出按钮。
///
/// 只在对应面板"用户设置要显示、但因窄窗被折叠"时出现：用户自己在设置里
/// 关掉的面板不提供抽屉入口，避免看起来像绕过了设置。
pub(super) fn drawer_toggles(app: &mut App, ui: &mut egui::Ui) {
    if !crate::ui::drawer::should_collapse(ui.ctx().content_rect().width()) {
        return;
    }
    let palette = app.palette;
    let lang = app.lang;
    // 右侧簇是 right_to_left 布局：先添加的先出现在右边。
    // 详情面板没有扫描结果时本就不显示内容（常驻模式同样空白），所以不给入口。
    if app.settings.show_details && app.tree.is_some() {
        let tip = if app.details_drawer_open {
            lang.t("Collapse the details drawer", "收起详情抽屉")
        } else {
            lang.t("Show details", "显示详情")
        };
        if drawer_toggle(
            ui,
            palette,
            "toolbar-details-drawer",
            "‹",
            app.details_drawer_open,
            tip,
        ) {
            app.details_drawer_open = !app.details_drawer_open;
        }
    }
    if app.settings.show_sidebar {
        let tip = if app.sidebar_drawer_open {
            lang.t("Collapse the sidebar drawer", "收起侧栏抽屉")
        } else {
            lang.t("Show sidebar", "显示侧栏")
        };
        if drawer_toggle(
            ui,
            palette,
            "toolbar-sidebar-drawer",
            "›",
            app.sidebar_drawer_open,
            tip,
        ) {
            app.sidebar_drawer_open = !app.sidebar_drawer_open;
        }
    }
}

/// 单个抽屉唤出按钮：紧凑 24×24，与顶栏帮助按钮同一套描边语言；打开中高亮。
fn drawer_toggle(
    ui: &mut egui::Ui,
    palette: Palette,
    id: &str,
    glyph: &str,
    open: bool,
    tooltip: &str,
) -> bool {
    let (fill, stroke, ink) = if open {
        (
            palette.accent_soft,
            egui::Stroke::new(1.0, palette.accent),
            palette.accent,
        )
    } else {
        (
            palette.panel_alt,
            egui::Stroke::new(1.0, palette.border),
            palette.dim,
        )
    };
    ui.push_id(id, |ui| {
        ui.add_sized(
            [m::DRAWER_TOGGLE_WIDTH, m::ROW_HEIGHT],
            egui::Button::new(RichText::new(glyph).size(15.0).strong().color(ink))
                .fill(fill)
                .stroke(stroke),
        )
    })
    .inner
    .on_hover_text(tooltip)
    .clicked()
}

/// 视图切换在窄窗折叠成下拉，避免 3 个 selectable_label 把主操作挤出屏幕。
/// 窄窗档（`compact`）进一步收窄，给抽屉唤出按钮让位。
pub(super) fn view_layout_combo(app: &mut App, ui: &mut egui::Ui, compact: bool) {
    let lang = app.lang;
    ui.push_id("toolbar-view-layout-combo", |ui| {
        let mut chosen = app.layout;
        let response = egui::ComboBox::from_id_salt("toolbar-view-layout-select")
            .selected_text(
                RichText::new(format!(
                    "{} {}",
                    lang.t("Views", "视图"),
                    app.layout.label()
                ))
                .size(11.0),
            )
            .width(if compact {
                m::VIEW_COMBO_WIDTH_TIGHT
            } else {
                m::VIEW_COMBO_WIDTH
            })
            .show_ui(ui, |ui| {
                for variant in ViewLayout::ALL {
                    ui.selectable_value(
                        &mut chosen,
                        variant,
                        format!("{} · {}", variant.label(), variant.description(lang)),
                    );
                }
            })
            .response;
        response.on_hover_text(lang.t(
            "How many treemap views share the scan",
            "多少个视图共享同一份扫描结果",
        ));
        if chosen != app.layout {
            app.set_layout(chosen);
        }
    });
}
