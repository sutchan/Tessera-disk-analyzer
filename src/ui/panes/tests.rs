//! 多视图布局降级（4→2→1）与窄窗提示文案的纯函数单测。

use tessera::i18n::Lang;

use super::*;

fn area(width: f32, height: f32) -> Rect {
    Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(width, height))
}

/// 2 列布局的临界宽度：2 * 220 + gap = 447 px。
fn column_boundary() -> f32 {
    2.0 * MIN_PANE_WIDTH + GAP
}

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
fn hint_wording_tracks_the_drawn_and_requested_layouts() {
    assert_eq!(
        shown_text(Lang::En, ViewLayout::One),
        "Window too narrow — showing 1 view temporarily"
    );
    assert_eq!(
        shown_text(Lang::ZhCn, ViewLayout::One),
        "窗口太窄，已临时显示 1 视图"
    );
    assert_eq!(
        shown_text(Lang::ZhCn, ViewLayout::Two),
        "窗口太窄，已临时显示 2 视图"
    );
    // 恢复目标永远是请求的布局，而不是降级后的布局。
    assert_eq!(
        restore_text(Lang::En, ViewLayout::Two),
        "widen it to get 2 back"
    );
    assert_eq!(
        restore_text(Lang::ZhCn, ViewLayout::Quad),
        "拉宽窗口即可恢复 4 视图"
    );
    // 中英成对：同一枚举两种语言都必须非空且互不相同。
    for layout in ViewLayout::ALL {
        assert_ne!(shown_text(Lang::En, layout), shown_text(Lang::ZhCn, layout));
        assert_ne!(
            restore_text(Lang::En, layout),
            restore_text(Lang::ZhCn, layout)
        );
    }
}

#[test]
fn hidden_note_only_warns_when_the_active_view_is_not_drawn() {
    // 4→2 降级、active=2（视图 3）被隐藏。
    assert_eq!(
        hidden_note(Lang::En, 2, 2, 4).as_deref(),
        Some("view 3 is hidden")
    );
    assert_eq!(
        hidden_note(Lang::ZhCn, 2, 2, 4).as_deref(),
        Some("视图 3 暂未显示")
    );
    // 2→1 降级、active=1（视图 2）被隐藏。
    assert_eq!(
        hidden_note(Lang::En, 1, 1, 2).as_deref(),
        Some("view 2 is hidden")
    );
    assert_eq!(
        hidden_note(Lang::ZhCn, 1, 1, 2).as_deref(),
        Some("视图 2 暂未显示")
    );
    // 活动视图仍然可见，或索引越界（不该发生）时不加提示。
    assert_eq!(hidden_note(Lang::En, 0, 2, 4), None);
    assert_eq!(hidden_note(Lang::En, 0, 1, 2), None);
    assert_eq!(hidden_note(Lang::En, 4, 2, 4), None);
}
