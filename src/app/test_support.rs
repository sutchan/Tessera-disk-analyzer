//! 仅用于单测的最小 `App` 构造：所有字段集中在此处，新增字段只需改一处。

use std::path::PathBuf;
use std::time::Instant;

use tessera::i18n::Lang;
use tessera::model::{Category, Node, Tree};
use tessera::scanner::Progress;
use tessera::tags::{Tag, TagSet};

use super::state::{View, ViewLayout};
use super::Settings;
use crate::app::App;
use crate::ui::dialogs::Picker;
use crate::ui::theme::{Palette, ThemeMode};

pub(crate) fn sample_tree(root_path: &str) -> Tree {
    let mut nodes = vec![
        Node::dir("root", None, 0),
        Node::dir("docs", Some(0), 1),
        Node::file("a.txt", Some(1), 2, 100, Category::Document),
        Node::file("b.txt", Some(1), 2, 200, Category::Document),
    ];
    nodes[1].children = vec![2, 3];
    nodes[0].children = vec![1];
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from(root_path),
        scanned_at: 0,
        elapsed_ms: 0,
        cancelled: false,
        permission_errors: 0,
        skipped_links: 0,
    };
    tree.finalize();
    tree
}

/// 只带 `name:a.txt` 一条规则的标签集：命中 id=2 并向上冒泡到父目录与 root。
pub(crate) fn tag_set() -> TagSet {
    let mut set = TagSet::default();
    assert!(set.add(Tag::new("Docs", 0x4f8cff, "name:a.txt")));
    set
}

pub(crate) fn test_app() -> App {
    let settings = Settings::default();
    let lang = Lang::En;
    let theme = ThemeMode::Dark;
    let start_dir = PathBuf::from("/tmp/root");
    App {
        settings,
        lang,
        settings_open: false,
        settings_tab: 0,
        volume_menu_open: false,
        sidebar_drawer_open: false,
        details_drawer_open: false,
        theme,
        palette: Palette::new(theme),
        applied_theme: None,
        reduced_motion: false,
        path_input: start_dir.display().to_string(),
        tree: None,
        tree_is_preview: false,
        last_preview: Instant::now(),
        generation: 0,
        content_version: 0,
        content_fingerprint: None,
        tree_version: 0,
        views: (0..1).map(|_| View::new_with_depth(0, 4)).collect(),
        active: 0,
        layout: ViewLayout::One,
        scanner: None,
        progress: Progress::default(),
        pending_scan: None,
        selected_volume: None,
        tags: TagSet::default(),
        tag_hits: Vec::new(),
        tag_dirty: false,
        last_tag_recompute: Instant::now(),
        tag_dialog: None,
        top_files: Vec::new(),
        frame_cache: Default::default(),
        cache: Vec::new(),
        snapshot_available: false,
        pending_snapshot: None,
        disks: Vec::new(),
        picker_open: false,
        picker: Picker::new(&start_dir, lang),
        export: None,
        help_open: false,
        status: None,
        completion: None,
        frames: 0,
        #[cfg(feature = "screenshot")]
        shot: None,
    }
}
