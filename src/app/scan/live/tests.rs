//! View reanchoring tests for successive shallow previews.

use std::sync::Arc;

use tessera::model::{Node, NodeId};

use crate::app::test_support::{sample_tree, test_app};

mod content;
mod tags;

#[test]
fn preview_to_preview_same_root_keeps_focus_and_selection() {
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tree_is_preview = true;
    {
        let view = &mut app.views[0];
        view.focus = 1;
        view.selected = Some(3);
        view.hovered = Some(2);
        view.history = vec![0, 1, 2];
    }

    // 下一次 preview：append-only arena 只追加节点，前 4 个 ID 保持不变。
    let mut next = sample_tree("/tmp/root");
    let extra = next.nodes.len() as NodeId;
    next.nodes.push(Node::dir("new", Some(1), 2));
    next.nodes[1].children.push(extra);
    next.finalize();
    app.install_preview(next);

    assert_eq!(app.views[0].focus, 1);
    assert_eq!(app.views[0].selected, Some(3));
    assert_eq!(app.views[0].hovered, Some(2));
    assert_eq!(app.views[0].history, vec![0, 1, 2]);
    // generation 语义本轮不变：预览刷新仍递增。
    assert_eq!(app.generation, 1);
}

#[test]
fn stable_preview_skips_path_remap_even_if_names_change() {
    // 旧树选中的是 id=2 ("a.txt")；新树同位置改名。稳定分支应保留 ID，
    // 若错误走了 remap 则会因 find_path 找不到旧路径而清空选中。
    let mut app = test_app();
    let old = sample_tree("/tmp/root");
    app.tree = Some(Arc::new(old.clone()));
    app.tree_is_preview = true;
    app.views[0].focus = 2;
    app.views[0].selected = Some(2);
    app.views[0].hovered = Some(2);
    app.views[0].history = vec![2];

    let mut next = old;
    next.nodes[2].name = "renamed.txt".into();
    app.install_preview(next);

    assert_eq!(app.views[0].focus, 2);
    assert_eq!(app.views[0].selected, Some(2));
    assert_eq!(app.views[0].hovered, Some(2));
    assert_eq!(app.views[0].history, vec![2]);
}

#[test]
fn completed_to_preview_still_remaps_by_path() {
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    // 完成扫描后的完整树：tree_is_preview == false，必须走路径 remap。
    app.tree_is_preview = false;
    app.views[0].focus = 3; // "b.txt"
    app.views[0].selected = Some(2); // "a.txt"
    app.views[0].history = vec![1, 3];

    let mut next = sample_tree("/tmp/root");
    // 节点顺序互换但 children 不变 → find_path 按名称解析，ID 随之互换。
    next.nodes.swap(2, 3);
    app.install_preview(next);

    assert_eq!(app.views[0].focus, 2);
    assert_eq!(app.views[0].selected, Some(3));
    assert_eq!(app.views[0].history, vec![1, 2]);
    assert_eq!(app.views[0].hovered, None);
}

#[test]
fn root_change_rebuilds_views() {
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tree_is_preview = true;
    app.views[0].focus = 3;
    app.views[0].selected = Some(2);
    app.views[0].history = vec![1, 3];

    app.install_preview(sample_tree("/tmp/other"));

    assert_eq!(app.views[0].focus, 0);
    assert_eq!(app.views[0].selected, None);
    assert_eq!(app.views[0].hovered, None);
    assert!(app.views[0].history.is_empty());
    assert_eq!(app.active, 0);
}

#[test]
fn stable_branch_drops_out_of_range_ids() {
    let mut app = test_app();
    app.tree = Some(Arc::new(sample_tree("/tmp/root")));
    app.tree_is_preview = true;
    let ghost: NodeId = 99;
    app.views[0].focus = ghost;
    app.views[0].selected = Some(ghost);
    app.views[0].hovered = Some(ghost);
    app.views[0].history = vec![1, ghost, 2];

    app.install_preview(sample_tree("/tmp/root"));

    assert_eq!(app.views[0].focus, 0);
    assert_eq!(app.views[0].selected, None);
    assert_eq!(app.views[0].hovered, None);
    assert_eq!(app.views[0].history, vec![1, 2]);
}
