//! Preview tag-hit debounce tests.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app::test_support::{sample_tree, tag_set, test_app};

#[test]
fn install_preview_defers_tag_recompute_to_the_debounce_window() {
    // 连续 260 ms 预览刷新不该每次都跑 O(N×T) 的 hits：窗口内只置脏。
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tree_is_preview = true;
    app.tags = tag_set();
    let now = Instant::now();
    app.last_tag_recompute = now;

    app.install_preview(sample_tree("/tmp/root"));

    assert!(app.tag_dirty, "预览换树必须置脏");
    assert!(
        app.tag_hits.is_empty(),
        "窗口内不应有全量重算，旧的命中掩码保持不变"
    );
    // 260 ms 后的下一次预览仍在窗口内 → 仍然跳过。
    assert!(!app.flush_preview_tags(now + Duration::from_millis(260)));
    assert!(app.tag_dirty);
}

#[test]
fn flush_preview_tags_recomputes_once_per_window() {
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tree_is_preview = true;
    app.tags = tag_set();
    let now = Instant::now();
    app.last_tag_recompute = now;
    app.install_preview(sample_tree("/tmp/root"));

    // 窗口到点：重算一次，命中 a.txt(id=2) 并冒泡到 docs 与 root。
    assert!(app.flush_preview_tags(now + Duration::from_millis(500)));
    assert!(!app.tag_dirty);
    assert_eq!(app.tag_hits.get(2).copied(), Some(1));
    assert_eq!(app.tag_hits.get(1).copied(), Some(1));
    assert_eq!(app.tag_hits.first().copied(), Some(1));

    // 没有新的脏标记时不重复重算。
    assert!(!app.flush_preview_tags(now + Duration::from_millis(1400)));

    // 再次换预览树 → 进入下一个窗口：从上次重算（t+500）起再等 500 ms。
    app.install_preview(sample_tree("/tmp/root"));
    assert!(app.tag_dirty);
    assert!(!app.flush_preview_tags(now + Duration::from_millis(600)));
    assert!(!app.flush_preview_tags(now + Duration::from_millis(999)));
    assert!(app.flush_preview_tags(now + Duration::from_millis(1000)));
    assert!(!app.tag_dirty);
}

#[test]
fn install_tree_always_flushes_the_pending_tag_recompute() {
    // 扫描结束：预览期留下的脏标记必须在安装完整结果时落地，不能漏。
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tree_is_preview = true;
    app.tags = tag_set();
    app.last_tag_recompute = Instant::now();
    app.install_preview(sample_tree("/tmp/root"));
    assert!(app.tag_dirty);
    assert!(app.tag_hits.is_empty());

    app.install_tree(Arc::new(sample_tree("/tmp/root")));

    assert!(!app.tag_dirty, "完整结果安装后不得残留脏标记");
    assert_eq!(app.tag_hits.get(2).copied(), Some(1));
}

#[test]
fn manual_tag_edit_stays_immediate_inside_the_window() {
    // 手动编辑路径不走 debounce：窗口内（刚刚重算过）也必须即时生效。
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tags = tag_set();
    app.last_tag_recompute = Instant::now();

    app.recompute_tags();

    assert!(!app.tag_dirty);
    assert_eq!(app.tag_hits.get(2).copied(), Some(1));
}
