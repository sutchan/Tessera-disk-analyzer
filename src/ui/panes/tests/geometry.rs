//! Pure geometry tests for pane downgrades and splitting.

use super::super::*;
use super::{area, column_boundary};

#[test]
fn quad_stays_quad_while_panes_are_wide_enough() {
    let boundary = area(column_boundary(), 600.0);
    assert_eq!(quad_pane_width(boundary), MIN_PANE_WIDTH);
    let plan = pane_plan(boundary, ViewLayout::Quad);
    assert_eq!(plan.layout, ViewLayout::Quad);
    assert_eq!(plan.wanted, ViewLayout::Quad);
    assert!(!plan.degraded);
}

#[test]
fn narrow_quad_degrades_to_two_without_touching_the_request() {
    let wanted = ViewLayout::Quad;
    let narrowed = pane_plan(area(column_boundary() - 1.0, 600.0), wanted);
    assert_eq!(narrowed.layout, ViewLayout::Two);
    assert!(narrowed.degraded);
    assert_eq!(wanted, ViewLayout::Quad, "the request itself is untouched");

    // Recovering the width restores the 4-view plan on the next frame.
    let recovered = pane_plan(area(1200.0, 600.0), wanted);
    assert_eq!(recovered.layout, ViewLayout::Quad);
    assert!(!recovered.degraded);
}

#[test]
fn two_stays_two_while_panes_are_wide_enough() {
    // 恰好 447 px：每格 220 px，仍可并排。
    let boundary = area(column_boundary(), 600.0);
    assert_eq!(two_pane_width(boundary), MIN_PANE_WIDTH);
    let plan = pane_plan(boundary, ViewLayout::Two);
    assert_eq!(plan.layout, ViewLayout::Two);
    assert_eq!(plan.wanted, ViewLayout::Two);
    assert!(!plan.degraded);
}

#[test]
fn narrow_two_degrades_to_one_and_recovers_with_width() {
    let wanted = ViewLayout::Two;
    let narrowed = pane_plan(area(column_boundary() - 1.0, 600.0), wanted);
    assert_eq!(narrowed.layout, ViewLayout::One);
    assert!(narrowed.degraded);
    assert_eq!(
        narrowed.wanted,
        ViewLayout::Two,
        "the request stays untouched"
    );
    // 只画第 0 个 pane 也必须有东西可画。
    assert_eq!(narrowed.layout.count(), 1);

    let recovered = pane_plan(area(column_boundary(), 600.0), wanted);
    assert_eq!(recovered.layout, ViewLayout::Two);
    assert!(!recovered.degraded);
}

#[test]
fn one_view_never_degrades() {
    for width in [0.0, 1.0, 40.0, 200.0, 446.0, 3000.0] {
        let plan = pane_plan(area(width, 400.0), ViewLayout::One);
        assert_eq!(plan.layout, ViewLayout::One, "width {width}");
        assert_eq!(plan.wanted, ViewLayout::One);
        assert!(!plan.degraded, "width {width}");
    }
}

#[test]
fn downgrades_are_single_step_and_always_leave_a_visible_pane() {
    let widths = [0.0, 30.0, 219.0, 446.0, 447.0, 800.0, 1600.0];
    for wanted in ViewLayout::ALL {
        for width in widths {
            let plan = pane_plan(area(width, 500.0), wanted);
            assert!(plan.layout.count() >= 1, "{wanted:?} @ {width}");
            assert!(
                plan.layout.count() <= wanted.count(),
                "{wanted:?} @ {width}"
            );
            // 单步降级：One 不变，Two 最多降一级，Quad 也只降一级。
            let expected = match wanted {
                ViewLayout::One => 1,
                ViewLayout::Two if width >= column_boundary() => 2,
                ViewLayout::Two => 1,
                ViewLayout::Quad if width >= column_boundary() => 4,
                ViewLayout::Quad => 2,
            };
            assert_eq!(plan.layout.count(), expected, "{wanted:?} @ {width}");
            assert_eq!(plan.degraded, plan.layout != wanted);
        }
    }
}

#[test]
fn degraded_two_view_keeps_both_first_panes_on_screen() {
    let rects = split(area(600.0, 400.0), ViewLayout::Two);
    assert_eq!(rects.len(), 2);
    assert!(rects.iter().all(|rect| rect.width() >= MIN_PANE_WIDTH));
    assert!(
        rects[0].right() < rects[1].left(),
        "the two panes must not overlap"
    );
}

#[test]
fn degraded_single_view_takes_the_whole_area() {
    let narrow = area(column_boundary() - 1.0, 400.0);
    let plan = pane_plan(narrow, ViewLayout::Two);
    assert_eq!(plan.layout, ViewLayout::One);
    let rects = split(narrow, plan.layout);
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0], narrow, "the surviving pane fills the area");
    assert!(
        rects[0].width() > column_width(narrow),
        "a single view is wider than either degraded column"
    );
}

#[test]
fn quad_panes_tile_the_area_without_overlap() {
    let rects = split(area(600.0, 400.0), ViewLayout::Quad);
    assert_eq!(rects.len(), 4);
    assert!(
        rects[0].right() < rects[1].left(),
        "columns must be separated"
    );
    assert!(rects[0].bottom() < rects[2].top(), "rows must be separated");
    // A sub-40 px area is skipped by `pane_inner`, which needs no extra guard
    // here: split only guarantees non-negative sizes, never a usable pane.
    let tiny = split(area(30.0, 30.0), ViewLayout::Two);
    assert_eq!(tiny.len(), 2);
    assert!(tiny
        .iter()
        .any(|rect| rect.width() < 40.0 || rect.height() < 40.0));
}

#[test]
fn quad_rects_never_escape_a_short_area() {
    // pane_plan 只按宽度降级，矮窗口仍能请求 Quad：行高不能被撑到 40 px
    // 否则第二行会画到可用区域之外（见 panes::split 的裁剪）。
    for (width, height) in [(600.0_f32, 50.0), (600.0, 20.0), (30.0, 30.0)] {
        let area = area(width, height);
        for rect in split(area, ViewLayout::Quad) {
            assert!(rect.min.x >= area.min.x - 0.01, "left overflow: {rect:?}");
            assert!(rect.min.y >= area.min.y - 0.01, "top overflow: {rect:?}");
            assert!(rect.max.x <= area.max.x + 0.01, "right overflow: {rect:?}");
            assert!(rect.max.y <= area.max.y + 0.01, "bottom overflow: {rect:?}");
        }
    }
}
