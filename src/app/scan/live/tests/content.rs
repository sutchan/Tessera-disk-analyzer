//! Content fingerprint / content-version / generation separation tests.

use std::sync::Arc;

use tessera::model::{Node, NodeId};

use crate::app::test_support::{sample_tree, test_app};
use crate::app::{App, LayoutKey};

/// 用当前 `content_version` 拼一个代表性 `LayoutKey`，area/filter 固定。
fn layout_key(app: &App) -> LayoutKey {
    let view = &app.views[0];
    LayoutKey {
        content_version: app.content_version,
        focus: view.focus,
        depth_limit: view.depth_limit,
        area: (0, 0, 100, 100),
        filter: view.filter_text.clone(),
    }
}

#[test]
fn content_fingerprint_is_nodes_total_size_and_root_children() {
    // sample_tree: 4 个节点、总字节 300、root 只有 docs 一个直接子项。
    let tree = sample_tree("/tmp/root");
    assert_eq!(crate::app::core::content_fingerprint(&tree), (4, 300, 1));
}

#[test]
fn identical_preview_keeps_content_version_and_layout_key() {
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let content_version = app.content_version;
    let key = layout_key(&app);
    assert_eq!(content_version, 1, "首棵树安装是一次内容变化");
    assert_eq!(app.generation, 1);

    // 连续两次内容完全相同的预览：content_version 不变、布局键稳定，
    // 但帧世代 generation 仍递增。
    app.install_preview(sample_tree("/tmp/root"));

    assert_eq!(
        app.content_version, content_version,
        "内容没变就不该失效布局"
    );
    assert_eq!(layout_key(&app), key, "LayoutKey 必须稳定，才能复用瓦片");
    assert_eq!(app.generation, 2, "generation 仍每次预览递增");
}

#[test]
fn preview_content_changes_advance_content_version() {
    // 节点数 +1（追加一个空目录；总字节与 root 子项数不变）。
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let before = app.content_version;
    let mut more_nodes = sample_tree("/tmp/root");
    let extra = more_nodes.nodes.len() as NodeId;
    more_nodes.nodes.push(Node::dir("new", Some(1), 2));
    more_nodes.nodes[1].children.push(extra);
    more_nodes.finalize();
    app.install_preview(more_nodes);
    assert_eq!(app.content_version, before + 1, "节点数变化必须失效布局");

    // total_size 变化（文件大小 100 → 150）。
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let before = app.content_version;
    let mut heavier = sample_tree("/tmp/root");
    heavier.nodes[2].own_size = 150;
    heavier.nodes[2].size = 150;
    heavier.finalize();
    assert_eq!(crate::app::core::content_fingerprint(&heavier), (4, 350, 1));
    app.install_preview(heavier);
    assert_eq!(app.content_version, before + 1, "总字节变化必须失效布局");

    // root 直接子项数变化（把 b.txt 从 docs 提到 root；节点数与总字节不变）。
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let before = app.content_version;
    let mut reparented = sample_tree("/tmp/root");
    reparented.nodes[1].children = vec![2];
    reparented.nodes[0].children = vec![1, 3];
    reparented.finalize();
    assert_eq!(
        crate::app::core::content_fingerprint(&reparented),
        (4, 300, 2)
    );
    app.install_preview(reparented);
    assert_eq!(
        app.content_version,
        before + 1,
        "root 子项数变化必须失效布局"
    );
}

#[test]
fn root_change_always_advances_content_version() {
    // 另一个 root 的浅层树三项指纹可能完全相同，但内容版本必须递增，
    // 否则会用上一棵树的瓦片。
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let before = app.content_version;
    app.install_preview(sample_tree("/tmp/other"));
    assert_eq!(app.content_version, before + 1);
}

#[test]
fn install_tree_always_advances_content_version() {
    // 完整树即使指纹与最后一次预览相同，也强制失效一次布局。
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let before = app.content_version;
    let generation = app.generation;
    app.install_tree(Arc::new(sample_tree("/tmp/root")));
    assert_eq!(app.content_version, before + 1);
    assert_eq!(app.generation, generation + 1);
    assert_eq!(
        app.content_fingerprint,
        Some((4, 300, 1)),
        "完整树安装要记录指纹，供后续预览比较"
    );
}

#[test]
fn unchanged_preview_skips_largest_files_recompute() {
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    assert!(!app.top_files.is_empty());

    // 指纹没变时沿用已有 top_files（用哨兵值验证确实没重算）。
    app.top_files = vec![99];
    app.install_preview(sample_tree("/tmp/root"));
    assert_eq!(
        app.top_files,
        vec![99],
        "内容相同时应跳过 O(N) 的 largest_files"
    );

    // 内容变化时必须重算。
    let mut heavier = sample_tree("/tmp/root");
    heavier.nodes[2].own_size = 150;
    heavier.nodes[2].size = 150;
    heavier.finalize();
    app.install_preview(heavier);
    assert_ne!(app.top_files, vec![99]);
    assert!(!app.top_files.is_empty());
}

#[test]
fn content_changed_preview_invalidates_tree_derived_caches() {
    // 同一 root 的预览每 260 ms 追加节点：`tree_version` 是过滤权重 /
    // 侧栏统计 / 详情列表的失效键，内容变化必须递增，内容不变则保持不变。
    let mut app = test_app();
    app.install_preview(sample_tree("/tmp/root"));
    let version = app.tree_version;
    assert_eq!(version, 1, "首棵预览树是一次内容变化");

    app.install_preview(sample_tree("/tmp/root"));
    assert_eq!(app.tree_version, version, "内容没变不该失效整树缓存");

    let mut more_nodes = sample_tree("/tmp/root");
    let extra = more_nodes.nodes.len() as NodeId;
    more_nodes.nodes.push(Node::dir("new", Some(1), 2));
    more_nodes.nodes[1].children.push(extra);
    more_nodes.finalize();
    app.install_preview(more_nodes);
    assert_eq!(app.tree_version, version + 1, "内容变化必须失效整树缓存");
    app.ensure_filtered(0);
    assert_eq!(
        app.views[0].filtered.len(),
        app.tree.as_ref().expect("preview installed").nodes.len(),
        "过滤权重必须覆盖新追加的节点"
    );
}
