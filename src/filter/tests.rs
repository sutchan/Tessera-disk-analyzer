use crate::model::Tree;

use super::*;
use crate::model::Category;

fn node(name: &str, size: u64, category: Category) -> Node {
    Node::file(name, None, 1, size, category)
}

#[test]
fn parses_sizes_and_types() {
    let f = Filter::parse(">10mb type:video,audio *.mp4 name:holiday");
    assert_eq!(f.min_size, Some(10 * 1024 * 1024));
    assert_eq!(f.categories.len(), 2);
    assert!(f.categories.contains(&Category::Video));
    assert!(f.categories.contains(&Category::Audio));
    assert_eq!(f.exts, vec!["mp4"]);
    assert_eq!(f.name.as_deref(), Some("holiday"));
    assert!(!f.is_empty());
}

#[test]
fn bare_words_become_name_filters() {
    let f = Filter::parse("node_modules");
    assert_eq!(f.name.as_deref(), Some("node_modules"));
    assert!(f.matches(&node("node_modules", 10, Category::Other)));
}

#[test]
fn quoted_text_keeps_spaces() {
    let f = Filter::parse("\"my documents\"");
    assert_eq!(f.name.as_deref(), Some("my documents"));
}

#[test]
fn size_bounds_apply() {
    let f = Filter::parse(">1kb <5kb");
    assert!(f.matches(&node("a.bin", 2048, Category::Other)));
    assert!(!f.matches(&node("b.bin", 1024, Category::Other)));
    assert!(!f.matches(&node("c.bin", 8192, Category::Other)));
}

#[test]
fn extension_and_kind() {
    let f = Filter::parse("ext:png file");
    assert!(f.matches(&node("pic.png", 10, Category::Image)));
    assert!(!f.matches(&node("pic.jpg", 10, Category::Image)));
    assert!(!f.matches(&Node::dir("folder", None, 1)));
}

#[test]
fn filter_keywords_are_case_insensitive() {
    let f = Filter::parse("TYPE:Video EXT:MP4 NAME:Cache");
    assert!(f.categories.contains(&Category::Video));
    assert_eq!(f.exts, vec!["mp4"]);
    assert_eq!(f.name.as_deref(), Some("Cache"));
    assert!(
        f.unknown.is_empty(),
        "no keyword should be reported unknown"
    );
    assert!(f.matches(&node("Cache.mp4", 10, Category::Video)));
    assert_eq!(Filter::parse("DIR").kind, Some(crate::model::NodeKind::Dir));
}

#[test]
fn empty_filter_matches_everything() {
    let f = Filter::parse("   ");
    assert!(f.is_empty());
    assert!(f.matches(&node("x", 1, Category::Other)));
    assert!(f.matches(&Node::dir("d", None, 0)));
    assert_eq!(f.describe(), "all entries");
}

#[test]
fn directory_filter_keeps_subtree_weight() {
    let mut nodes = vec![
        Node::dir("root", None, 0),
        Node::dir("folder", Some(0), 1),
        Node::file("a.bin", Some(1), 2, 300, Category::Other),
    ];
    nodes[0].children = vec![1];
    nodes[1].children = vec![2];
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: std::path::PathBuf::from("root"),
        scanned_at: 1,
        elapsed_ms: 1,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    tree.finalize();
    let dir_filter = Filter::parse("dir");
    let sizes = filtered_sizes(&tree, &dir_filter);
    assert!(sizes[1] > 0, "folder tile must stay visible");
    assert_eq!(sizes[2], 0, "files are excluded by a folder filter");
    assert_eq!(sizes[1], sizes[0]);
    let file_filter = Filter::parse("file");
    let sizes = filtered_sizes(&tree, &file_filter);
    assert_eq!(sizes[1], 300);
    assert_eq!(sizes[2], 300);
}

#[test]
fn unknown_operator_does_not_silently_match_all() {
    let f = Filter::parse("type:vidoe");
    assert!(!f.is_empty());
    assert!(f.describe().contains("unrecognized"));
    assert!(!f.matches(&node("movie.mp4", 10, Category::Video)));
}

#[test]
fn unknown_type_token_is_reported_once() {
    let f = Filter::parse("type:xyz,abc");
    let describe = f.describe();
    assert_eq!(describe.matches("unrecognized").count(), 1);
    let f = Filter::parse("type:video,xyz");
    assert!(f.categories.contains(&Category::Video));
    assert_eq!(f.describe().matches("unrecognized").count(), 1);
}

#[test]
fn parse_with_errors_is_empty_for_valid_input() {
    let (filter, errors) = Filter::parse_with_errors(">10mb *.mp4 type:video name:cache");
    assert!(errors.is_empty());
    assert!(!filter.is_empty());
    assert_eq!(filter, Filter::parse(">10mb *.mp4 type:video name:cache"));
}

#[test]
fn parse_with_errors_surfaces_unknown_tokens() {
    let (filter, errors) = Filter::parse_with_errors(">10mb typo:video type:nope");
    assert_eq!(filter, Filter::parse(">10mb typo:video type:nope"));
    assert_eq!(
        errors,
        vec![
            "Unrecognized token: typo:video".to_string(),
            "Unrecognized token: type:nope".to_string(),
        ]
    );
    // The filter still applies (matches nothing) rather than silently passing.
    assert!(!filter.matches(&node("movie.mp4", 20 * 1024 * 1024, Category::Video)));
}
