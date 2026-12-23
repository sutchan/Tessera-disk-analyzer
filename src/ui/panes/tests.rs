//! 多视图布局降级（4→2→1）与窄窗提示文案的纯函数单测。

use super::*;

fn area(width: f32, height: f32) -> Rect {
    Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(width, height))
}

/// 2 列布局的临界宽度：2 * 220 + gap = 447 px。
fn column_boundary() -> f32 {
    2.0 * MIN_PANE_WIDTH + GAP
}

mod geometry;
mod hint;
