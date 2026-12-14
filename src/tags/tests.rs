use std::path::PathBuf;

use super::*;

use crate::model::{Category, Node};

fn tree() -> Tree {
    let mut nodes = vec![
        Node::dir("root", None, 0),
        Node::dir("movies", Some(0), 1),
        Node::file("holiday.mp4", Some(1), 2, 900, Category::Video),
        Node::file("notes.txt", Some(0), 1, 100, Category::Document),
    ];
    nodes[1].children = vec![2];
    nodes[0].children = vec![1, 3];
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
fn text_roundtrip_keeps_rules_and_colors() {
    let text = "Videos | 8b6cf0 | type:video\n# comment\nCaches | #d9646d | name:cache\n";
    let set = TagSet::parse(text);
    assert_eq!(set.len(), 2);
    assert_eq!(set.tag(0).unwrap().label, "Videos");
    assert_eq!(set.tag(0).unwrap().color, 0x8b6cf0);
    assert_eq!(set.tag(0).unwrap().rule(), "type:video");
    let again = TagSet::parse(&set.to_text());
    assert_eq!(again.len(), 2);
    assert_eq!(again.tag(1).unwrap().color, 0xd9646d);
}

#[test]
fn hits_include_descendants() {
    let set = TagSet::parse("Videos | 8b6cf0 | type:video\n");
    let tree = tree();
    let hits = set.hits(&tree);
    assert_eq!(hits[2], 0b1); // holiday.mp4
    assert_eq!(hits[1], 0b1); // movies folder inherits
    assert_eq!(hits[0], 0b1); // root inherits
    assert_eq!(hits[3], 0); // notes.txt
}

#[test]
fn empty_rules_are_rejected() {
    let mut set = TagSet::default();
    assert!(!set.add(Tag::new("", 0xffffff, "type:video")));
    assert!(!set.add(Tag::new("Nothing", 0xffffff, "  ")));
    assert!(set.add(Tag::new("Video", 0xffffff, "type:video")));
    assert!(set
        .tag(0)
        .unwrap()
        .matches(&Node::file("a.mp4", None, 1, 10, Category::Video)));
}

#[test]
fn parse_rejects_rules_that_would_corrupt_the_file() {
    let text = "Bad | 8b6cf0 | name:a|b\nGood | 8b6cf0 | name:ok\n";
    let set = TagSet::parse(text);
    assert_eq!(set.len(), 1);
    assert_eq!(set.tag(0).unwrap().label, "Good");
}

#[test]
fn add_rejects_tags_past_max() {
    let mut set = TagSet::default();
    for index in 0..MAX_TAGS {
        assert!(set.add(Tag::new(
            format!("T{index}"),
            COLORS[index % COLORS.len()],
            "type:video",
        )));
    }
    assert!(set.full());
    assert!(!set.add(Tag::new("Extra", 0xffffff, "type:video")));
    assert_eq!(set.len(), MAX_TAGS);
}

#[test]
fn extra_tag_slots_do_not_shift_mask_past_max() {
    // A hand-built set could exceed MAX_TAGS; hits() must ignore the extra
    // slots instead of shifting a u16 by 16 or more.
    let mut set = TagSet::default();
    for index in 0..(MAX_TAGS + 1) {
        set.push_unchecked(Tag::new(
            format!("T{index}"),
            COLORS[index % COLORS.len()],
            "type:video",
        ));
    }
    let tree = tree();
    let hits = set.hits(&tree);
    let allowed = (1u16 << MAX_TAGS) - 1;
    for mask in &hits {
        assert!(*mask & !allowed == 0);
    }
}
