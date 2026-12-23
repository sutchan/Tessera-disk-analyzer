//! Narrow-window hint wording and hidden-view notes.

use super::super::*;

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
