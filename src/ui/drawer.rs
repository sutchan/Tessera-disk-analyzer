//! 窄窗（窗口宽度 < 700 pt）下的覆盖式抽屉：把侧栏/详情从常驻面板折叠为临时覆盖层。
//!
//! 折叠是**运行时行为**：用户的 `Settings::show_sidebar` / `show_details`
//! 持久化设置保持原样，窗口拉宽到阈值以上即恢复固定面板。抽屉开关只活在
//! `App` 的运行时字段里，不进设置文件。

use eframe::egui::{self, Align2, Color32, Id, RichText, Stroke, Ui};
use tessera::i18n::Lang;

use crate::ui::theme::Palette;

/// 窗口宽度低于该值时，两侧面板折叠为抽屉。
///
/// 与 `toolbar_metrics::TIGHT_MIN_WIDTH` 同源：工具栏在同一宽度切换到紧致
/// 路径框，两处阈值不会漂移。
pub const COLLAPSE_MAX_WIDTH: f32 = 700.0;

/// 抽屉最窄宽度：再窄内容就没法用了，宁可靠向窗口边缘。
pub const MIN_WIDTH: f32 = 220.0;
/// 抽屉与窗口左右边缘至少保留的余量（窄窗时按窗口宽度收缩）。
const EDGE_GUTTER: f32 = 24.0;
/// 背板压暗强度：够区分层级，又不把树图压成黑块。
const BACKDROP_ALPHA: u8 = 88;
/// 抽屉最小高度，防止极端窗口把内容压成一条缝。
const MIN_HEIGHT: f32 = 160.0;

/// 窗口宽度是否窄到需要把侧栏/详情折叠为抽屉。
///
/// 传入窗口宽度（`ctx.content_rect().width()`）而不是面板可用宽度：面板本身
/// 会占宽，用可用宽度判定会自相矛盾（面板画出来之后永远更窄）。纯函数，便于单测。
pub fn should_collapse(window_width: f32) -> bool {
    window_width < COLLAPSE_MAX_WIDTH
}

/// 抽屉宽度：以面板首选宽度为准，但不超出窗口宽度减去两侧余量。
pub fn drawer_width(window_width: f32, preferred: f32) -> f32 {
    let ceiling = (window_width - EDGE_GUTTER).max(MIN_WIDTH);
    preferred.min(ceiling).max(MIN_WIDTH)
}

/// 抽屉停靠方向（对应左侧栏 / 右详情）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
}

/// 覆盖式抽屉外壳。
///
/// [`egui::Modal`] 提供整屏背板：点背板、按 Esc、点标题栏右侧的 `×` 都会让本函数
/// 返回 `true`（要求关闭），调用方只负责把运行时开关置回 `false`。`top` 是抽屉
/// 顶部让出的高度（工具栏高度），抽屉贴在 `top` 之下，左/右贴边展开。
///
/// 返回 `true` 表示用户本帧要求关闭抽屉。
#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &egui::Context,
    id: Id,
    edge: Edge,
    top: f32,
    palette: Palette,
    lang: Lang,
    title: &str,
    preferred_width: f32,
    body: impl FnOnce(&mut Ui),
) -> bool {
    let screen = ctx.content_rect();
    let width = drawer_width(screen.width(), preferred_width);
    let height = (screen.height() - top).max(MIN_HEIGHT);
    let anchor = match edge {
        Edge::Left => Align2::LEFT_TOP,
        Edge::Right => Align2::RIGHT_TOP,
    };

    let mut close = false;
    let modal = egui::Modal::new(id)
        .backdrop_color(Color32::from_black_alpha(BACKDROP_ALPHA))
        .frame(
            egui::Frame::NONE
                .fill(palette.panel)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 10,
                    top: 6,
                    bottom: 6,
                }),
        )
        .area(egui::Modal::default_area(id).anchor(anchor, egui::vec2(0.0, top)))
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.set_min_height(height);
            ui.set_max_height(height);
            ui.push_id(id.with("shell"), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).size(13.0).strong().color(palette.text))
                        .on_hover_text(lang.t(
                            "Temporary drawer while the window is narrow — widen the window to dock it again.",
                            "窗口较窄时的临时抽屉 — 拉宽窗口即恢复固定面板。",
                        ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let hit = ui
                            .push_id(id.with("close"), |ui| {
                                ui.add(
                                    egui::Button::new(
                                        RichText::new("×").size(15.0).color(palette.dim),
                                    )
                                    .frame(false),
                                )
                            })
                            .inner
                            .on_hover_text(lang.t("Close", "收起"));
                        if hit.clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(2.0);
                ui.separator();
                body(ui);
            });
        });
    close || modal.should_close()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapse_starts_one_point_below_the_threshold() {
        assert!(should_collapse(699.0), "699 pt 仍是窄窗");
        assert!(!should_collapse(COLLAPSE_MAX_WIDTH), "700 pt 恢复常驻面板");
        assert!(!should_collapse(701.0));
        assert!(!should_collapse(1400.0));
    }

    #[test]
    fn drawer_width_keeps_the_panel_preference_until_the_window_shrinks() {
        assert_eq!(drawer_width(1400.0, 252.0), 252.0);
        assert_eq!(drawer_width(700.0, 272.0), 272.0);
        // 窗口 500：ceiling = 500 - 24 = 476，仍大于首选宽度。
        assert_eq!(drawer_width(500.0, 272.0), 272.0);
        // 窗口 280：ceiling = 256，抽屉跟着收窄。
        assert_eq!(drawer_width(280.0, 272.0), 256.0);
        // 窗口极窄：不低于最小宽度。
        assert_eq!(drawer_width(200.0, 272.0), MIN_WIDTH);
        assert!(drawer_width(280.0, 272.0) >= MIN_WIDTH);
    }
}
