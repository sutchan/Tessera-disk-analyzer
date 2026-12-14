//! 帧缓存的命中与失效行为测试。

use std::path::PathBuf;

use tessera::model::{Category, Node, NodeId, Tree};

use super::FrameCache;
use crate::app::View;

fn tree() -> Tree {
    let mut nodes = vec![
        Node::dir("root", None, 0),
        Node::dir("docs", Some(0), 1),
        Node::file("a", Some(1), 2, 100, Category::Document),
        Node::file("b", Some(1), 2, 300, Category::Image),
        Node::file("c", Some(0), 1, 50, Category::Other),
    ];
    nodes[1].children = vec![2, 3];
    nodes[0].children = vec![1, 4];
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("/tmp/root"),
        scanned_at: 0,
        elapsed_ms: 0,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    tree.finalize();
    tree
}

#[test]
fn totals_are_cached_until_generation_changes() {
    let mut tree = tree();
    let mut cache = FrameCache::default();
    let first = cache.category_totals(&tree, 7);
    assert_eq!(first, [300, 0, 0, 0, 0, 100, 0, 0, 50]);

    // 同一 generation 命中缓存：就地改树不应反映到统计。
    tree.nodes[3].size = 900;
    assert_eq!(cache.category_totals(&tree, 7), first);

    // generation 变化后重新遍历。
    assert_eq!(
        cache.category_totals(&tree, 8),
        [900, 0, 0, 0, 0, 100, 0, 0, 50]
    );
}

#[test]
fn stable_content_version_survives_preview_refresh_ticks() {
    let base = tree();
    let tree = base.clone();
    let mut cache = FrameCache::default();
    let view = View::new(0);
    let content_version = 3u64;

    let totals = cache.category_totals(&tree, content_version);
    let (rows, _) = cache.children(&tree, &view, content_version);
    let first_weight = rows[0].weight;

    // A live preview installs a fresh shallow tree every 260 ms. Those ticks
    // advance the display generation but not the content version, so the
    // expensive whole-tree walks must stay cached.
    for preview_generation in 4..40u64 {
        assert_eq!(cache.category_totals(&tree, content_version), totals);
        let (rows, _) = cache.children(&tree, &view, content_version);
        assert_eq!(rows[0].weight, first_weight);
        assert_ne!(preview_generation, content_version);
    }

    // A real content change recomputes once.
    let mut changed = base;
    changed.nodes[3].size = 777;
    assert_eq!(
        cache.category_totals(&changed, content_version + 1),
        [777, 0, 0, 0, 0, 100, 0, 0, 50]
    );
}

#[test]
fn children_are_cached_by_generation_focus_and_filter() {
    let mut tree = tree();
    let mut cache = FrameCache::default();
    let view = View::new(0);

    let (rows, total) = cache.children(&tree, &view, 3);
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, 1);
    assert_eq!(rows[1].id, 4);

    // 同一 generation 命中缓存：就地改树不应反映到列表。
    tree.nodes[4].size = 999;
    let (rows, _) = cache.children(&tree, &view, 3);
    assert_eq!(rows[1].weight, 50);

    // generation 变化后重算。
    let (rows, _) = cache.children(&tree, &view, 4);
    assert_eq!(rows[0].id, 4);
    assert_eq!(rows[0].weight, 999);

    // focus 变化后返回新目录的子节点。
    let child_view = View::new(1);
    let (rows, total) = cache.children(&tree, &child_view, 4);
    assert_eq!(total, 2);
    assert_eq!(rows[0].id, 3);
    assert_eq!(rows[1].id, 2);

    // filter_text 变化后重新计算，即便 Filter 本身为空。
    let mut filtered_view = View::new(0);
    filtered_view.filter_text = "x".into();
    let (rows, _) = cache.children(&tree, &filtered_view, 4);
    assert_eq!(rows[0].weight, 999);
}

#[test]
fn children_are_sorted_and_truncated() {
    let mut tree = tree();
    tree.nodes[0].children = (5..255).collect();
    tree.nodes.extend(
        (5..255).map(|i| Node::file(format!("f{i}"), Some(0), 1, i as u64, Category::Other)),
    );
    let mut cache = FrameCache::default();
    let view = View::new(0);
    let (rows, total) = cache.children(&tree, &view, 1);
    assert_eq!(total, 250);
    assert_eq!(rows.len(), 200);
    assert_eq!(rows[0].weight, 254);
}

#[test]
fn zero_weight_children_are_hidden_only_when_filtering() {
    let mut tree = tree();
    let empty_id = tree.nodes.len() as NodeId;
    tree.nodes.push(Node::dir("empty", Some(0), 1));
    tree.nodes[0].children.push(empty_id);
    tree.finalize();

    let mut cache = FrameCache::default();
    let view = View::new(0);
    let (rows, total) = cache.children(&tree, &view, 7);
    assert_eq!(total, 3);
    assert!(
        rows.iter().any(|row| row.id == empty_id && row.weight == 0),
        "an empty directory is real content when no filter is active"
    );

    let mut filtered_view = View::new(0);
    filtered_view.filter_text = "x".into();
    filtered_view.filter = tessera::filter::Filter::parse("x");
    filtered_view.filtered = vec![0; tree.nodes.len()];
    let (rows, total) = cache.children(&tree, &filtered_view, 7);
    assert_eq!(total, 0);
    assert!(rows.is_empty(), "a filter must hide zero-weight entries");
}
