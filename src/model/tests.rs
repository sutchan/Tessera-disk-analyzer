use std::path::PathBuf;

use super::*;

fn sample() -> Tree {
    let mut nodes = vec![
        Node::dir("root", None, 0),
        Node::dir("docs", Some(0), 1),
        Node::file("a.txt", Some(1), 2, 100, Category::Document),
        Node::file("b.png", Some(1), 2, 300, Category::Image),
        Node::file("c.bin", Some(0), 1, 50, Category::Other),
    ];
    nodes[1].children = vec![2, 3];
    nodes[0].children = vec![1, 4];
    nodes[1].own_size = 0;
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
fn aggregation_sums_subtree() {
    let tree = sample();
    assert_eq!(tree.total_size(), 450);
    assert_eq!(tree.total_files(), 3);
    assert_eq!(tree.node(1).size, 400);
    assert_eq!(tree.total_dirs(), 2);
}

#[test]
fn children_are_sorted_by_size() {
    let tree = sample();
    assert_eq!(tree.children(0), &[1, 4]);
    assert_eq!(tree.children(1), &[3, 2]);
}

#[test]
fn contains_rejects_out_of_range_ids() {
    let tree = sample();
    assert!(tree.contains(0));
    assert!(tree.contains(4));
    assert!(!tree.contains(5));
    assert!(!tree.contains(u32::MAX));
}

#[test]
fn path_is_reconstructed() {
    let tree = sample();
    assert_eq!(tree.path_of(3), PathBuf::from("/tmp/root/docs/b.png"));
    assert_eq!(
        tree.find_path(&PathBuf::from("/tmp/root/docs/b.png")),
        Some(3)
    );
    assert_eq!(tree.find_path(&PathBuf::from("/tmp/root")), Some(0));
    assert_eq!(tree.find_path(&PathBuf::from("/tmp/root/missing")), None);
    assert_eq!(tree.find_path(&PathBuf::from("/other/root")), None);
}

#[test]
fn largest_files_are_ranked() {
    let tree = sample();
    let top = tree.largest_files(2);
    assert_eq!(top.len(), 2);
    assert_eq!(tree.node(top[0]).name, "b.png");
    assert_eq!(tree.node(top[1]).name, "a.txt");
}

#[test]
fn categories_are_summed() {
    let tree = sample();
    let totals = tree.category_totals();
    assert_eq!(totals[category_index(Category::Document)], 100);
    assert_eq!(totals[category_index(Category::Image)], 300);
    assert_eq!(totals[category_index(Category::Other)], 50);
}

#[test]
fn finalize_terminates_on_a_malformed_cycle() {
    // A hand-built tree whose two folders point at each other must not make
    // the bottom-up aggregation loop forever.
    let mut tree = Tree {
        nodes: vec![
            Node::dir("root", None, 0),
            Node::dir("a", Some(0), 1),
            Node::dir("b", Some(0), 1),
        ],
        root: 0,
        root_path: PathBuf::from("/tmp/root"),
        scanned_at: 0,
        elapsed_ms: 0,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    tree.nodes[1].children = vec![2];
    tree.nodes[2].children = vec![1];
    tree.nodes[0].children = vec![1, 2];
    tree.finalize();
    // The walk visited every id at most once and still produced a bounded tree.
    assert_eq!(tree.nodes.len(), 3);
    assert!(tree.total_size() < u64::MAX);
}
