//! Multi-view treemap panes: layout, per-pane header, interaction and tooltip.

use eframe::egui::{self, Rect};
use tessera::i18n::Lang;

use crate::app::{App, ViewLayout};

const HEADER: f32 = 21.0;
const GAP: f32 = 7.0;
/// Narrowest pane that still draws a usable treemap. Below it a 2×2 grid
/// collapses to the 2-view layout, and 2 views collapse to a single view,
/// until the window is widened again.
const MIN_PANE_WIDTH: f32 = 220.0;

/// How the requested layout actually fits the available area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PanePlan {
    /// Layout that gets drawn; may be a temporary downgrade of the request.
    pub layout: ViewLayout,
    /// What the user asked for; `layout != wanted` means a downgrade.
    pub wanted: ViewLayout,
    /// True when `layout` differs from `app.layout` (nothing is persisted).
    pub degraded: bool,
}

/// Fit the requested layout into `area` without touching `app.layout`: a 2×2
/// grid whose panes would be too narrow falls back to two columns, and two
/// columns that would be too narrow fall back to a single view. The downgrade
/// is reported so the UI can explain it.
///
/// One step per request: a 4-view request lands on 2 views even when those
/// panes are also narrow, so the user keeps the widest layout the request
/// allows instead of jumping straight to a single view.
pub(super) fn pane_plan(area: Rect, wanted: ViewLayout) -> PanePlan {
    let layout = match wanted {
        ViewLayout::Quad if quad_pane_width(area) < MIN_PANE_WIDTH => ViewLayout::Two,
        ViewLayout::Two if two_pane_width(area) < MIN_PANE_WIDTH => ViewLayout::One,
        _ => wanted,
    };
    PanePlan {
        layout,
        wanted,
        degraded: layout != wanted,
    }
}

/// Width of one column in a 2-column layout; `Two` and `Quad` share it.
fn column_width(area: Rect) -> f32 {
    (area.width() - GAP) / 2.0
}

/// Pane width of a 2×2 grid before `split` clamps it to a minimum.
pub(super) fn quad_pane_width(area: Rect) -> f32 {
    column_width(area)
}

/// Pane width of the 2-view layout before `split` clamps it to a minimum.
pub(super) fn two_pane_width(area: Rect) -> f32 {
    column_width(area)
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let area = ui.available_rect_before_wrap();
    let plan = pane_plan(area, app.layout);
    let rects = split(area, plan.layout);
    for (index, rect) in rects.into_iter().enumerate() {
        if index >= app.views.len() {
            break;
        }
        pane(app, ui, rect, index);
    }
    if plan.degraded {
        narrow_hint(app, ui, plan);
    }
}

/// 视图在窄窗被临时降级时提示原因，避免用户以为视图丢了。
fn narrow_hint(app: &App, ui: &mut egui::Ui, plan: PanePlan) {
    let palette = app.palette;
    let lang = app.lang;
    let mut text = format!(
        "{} · {}",
        shown_text(lang, plan.layout),
        restore_text(lang, plan.wanted)
    );
    let drawn = plan.layout.count();
    if let Some(note) = hidden_note(lang, app.active, drawn, app.views.len()) {
        text.push_str(" · ");
        text.push_str(&note);
    }
    egui::Area::new(egui::Id::unique("panes-narrow-hint"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -34.0))
        .interactable(false)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(palette.panel_alt)
                .stroke(egui::Stroke::new(1.0, palette.border))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(text.as_str())
                            .size(11.0)
                            .color(palette.dim),
                    );
                });
        });
}

/// 提示首句：说明当前实际画了几个视图（1 或 2）。
fn shown_text(lang: Lang, layout: ViewLayout) -> &'static str {
    match layout {
        ViewLayout::One => lang.t(
            "Window too narrow — showing 1 view temporarily",
            "窗口太窄，已临时显示 1 视图",
        ),
        _ => lang.t(
            "Window too narrow — showing 2 views temporarily",
            "窗口太窄，已临时显示 2 视图",
        ),
    }
}

/// 提示次句：拉宽后能恢复的视图数，即用户请求的布局。
fn restore_text(lang: Lang, wanted: ViewLayout) -> &'static str {
    match wanted {
        ViewLayout::Two => lang.t("widen it to get 2 back", "拉宽窗口即可恢复 2 视图"),
        _ => lang.t("widen it to get 4 back", "拉宽窗口即可恢复 4 视图"),
    }
}

/// 活动视图被降级隐藏时补一句说明；`drawn` 是实际画出的视图数。
fn hidden_note(lang: Lang, active: usize, drawn: usize, total: usize) -> Option<String> {
    if active < drawn || active >= total {
        return None;
    }
    Some(format!(
        "{} {} {}",
        lang.t("view", "视图"),
        active + 1,
        lang.t("is hidden", "暂未显示")
    ))
}

fn split(area: Rect, layout: ViewLayout) -> Vec<Rect> {
    let gap = GAP;
    let rects = match layout {
        ViewLayout::One => vec![area],
        ViewLayout::Two => {
            let width = column_width(area).max(40.0);
            vec![
                Rect::from_min_size(area.min, egui::vec2(width, area.height())),
                Rect::from_min_max(egui::pos2(area.min.x + width + gap, area.min.y), area.max),
            ]
        }
        ViewLayout::Quad => {
            let width = column_width(area).max(40.0);
            // 只有 pane_plan 保证列宽够用，行高没有对应分档：不能把每行硬撑到
            // 40 px，否则矮窗口的第二行会画到区域外面。交给 pane_inner 的尺寸
            // 守卫跳过太小的格子。
            let height = ((area.height() - gap) / 2.0).max(0.0);
            let xs = [area.min.x, area.min.x + width + gap];
            let ys = [area.min.y, area.min.y + height + gap];
            let mut out = Vec::with_capacity(4);
            for y in ys {
                for x in xs {
                    out.push(Rect::from_min_size(
                        egui::pos2(x, y),
                        egui::vec2(width, height),
                    ));
                }
            }
            out
        }
    };
    // 面板矩形一律裁剪到可用区域内，避免极小窗口下绘制越界。
    rects.into_iter().map(|rect| rect.intersect(area)).collect()
}

mod header;
mod pane;
mod path;

pub(crate) use pane::pane;

#[cfg(test)]
mod tests;
