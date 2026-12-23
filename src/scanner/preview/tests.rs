use super::*;
use crate::model::{Category, Node};

#[test]
fn root_only_preview_is_available() {
    let nodes = vec![Node::dir("root", None, 0)];
    let tree = build_from(&nodes, Path::new("root"), 0, 0, 0, false).unwrap();
    assert_eq!(tree.nodes.len(), 1);
    assert_eq!(tree.root, 0);
    assert_eq!(tree.total_dirs(), 1);
    assert_eq!(tree.total_files(), 0);
}

#[test]
fn folds_deep_files_into_visible_ancestors() {
    let mut nodes = vec![Node::dir("root", None, 0)];
    nodes.push(Node::dir("a", Some(0), 1));
    nodes.push(Node::file("root.bin", Some(0), 1, 10, Category::Other));
    nodes.push(Node::dir("deep", Some(1), 2));
    nodes.push(Node::dir("deeper", Some(3), 3));
    nodes.push(Node::dir("hidden", Some(4), 4));
    nodes.push(Node::file("small.bin", Some(5), 5, 90, Category::Other));

    let tree = build_from(&nodes, Path::new("root"), 12, 0, 0, false).unwrap();
    assert_eq!(tree.total_size(), 100);
    assert_eq!(tree.total_files(), 2);
    assert_eq!(tree.total_dirs(), 5);
    assert_eq!(
        tree.children(tree.root).len(),
        2,
        "root files and top-level folder are visible"
    );
    let folder = tree
        .children(tree.root)
        .iter()
        .find(|id| tree.node(**id).name == "a")
        .copied()
        .unwrap();
    assert_eq!(tree.node(folder).size, 90);
}

#[test]
fn cancelled_preview_is_marked_partial() {
    let nodes = vec![Node::dir("root", None, 0)];
    let tree = build_from(&nodes, Path::new("root"), 0, 0, 0, true).unwrap();
    assert!(tree.cancelled);
    let live = build_from(&nodes, Path::new("root"), 0, 0, 0, false).unwrap();
    assert!(!live.cancelled);
}
