//! Snapshot round-trip and corrupt-header tests.
//!
//! Malformed node records live in the `malformed` child module so this file
//! stays within the 200-line limit from the project standard.

use crate::model::{Category, Node};

use super::*;

mod malformed;

fn sample() -> Tree {
    let mut nodes = vec![
        Node::dir("C:\\demo", None, 0),
        Node::dir("media", Some(0), 1),
        Node::file("clip.mp4", Some(1), 2, 900, Category::Video),
    ];
    nodes[1].children = vec![2];
    nodes[0].children = vec![1];
    nodes[2].streams = 1;
    nodes[2].stream_bytes = 4096;
    let mut tree = Tree {
        nodes,
        root: 0,
        root_path: PathBuf::from("C:\\demo"),
        scanned_at: 42,
        elapsed_ms: 10,
        cancelled: false,
        permission_errors: 1,
        skipped_links: 2,
    };
    tree.finalize();
    tree
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "tessera-cache-{name}-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

/// Writes a synthetic snapshot and returns its path; each caller removes it.
pub(super) fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
    let path = temp_path(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// No `<snapshot>.<pid>-<seq>.tmp` sibling survives a successful save.
fn no_temp_leftovers(path: &std::path::Path) -> bool {
    let Some(parent) = path.parent() else {
        return true;
    };
    let Some(name) = path.file_name() else {
        return true;
    };
    let prefix = format!("{}.", name.to_string_lossy());
    let Ok(entries) = std::fs::read_dir(parent) else {
        return true;
    };
    !entries.filter_map(|entry| entry.ok()).any(|entry| {
        let file = entry.file_name().to_string_lossy().to_string();
        file.starts_with(&prefix) && file.ends_with(".tmp")
    })
}

#[test]
fn snapshot_roundtrip_preserves_the_tree() {
    let path = temp_path("roundtrip");
    let tree = sample();
    let bytes = save(&tree, &path).unwrap();
    assert!(bytes > 16);
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.root_path, tree.root_path);
    assert_eq!(loaded.total_size(), tree.total_size());
    assert_eq!(loaded.total_files(), 1);
    assert_eq!(loaded.total_stream_bytes(), 4096);
    assert_eq!(loaded.permission_errors, 1);
    assert_eq!(loaded.node(loaded.root).children, vec![1]);
    assert_eq!(loaded.node(1).children, vec![2]);
    assert!(no_temp_leftovers(&path));
    std::fs::remove_file(&path).ok();
}

#[test]
fn long_root_path_roundtrips_without_overbounding() {
    let mut tree = sample();
    tree.root_path = PathBuf::from("D:\\very\\long\\directory\\path\\used\\as\\the\\scan\\root");
    let path = temp_path("long");
    save(&tree, &path).unwrap();
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.root_path, tree.root_path);
    std::fs::remove_file(&path).ok();
}

#[test]
fn oversized_headers_are_rejected_without_allocating() {
    let path = temp_path("count");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes()); // root
    bytes.extend_from_slice(&0u32.to_le_bytes()); // root path length
    bytes.extend_from_slice(&0u64.to_le_bytes()); // scanned_at
    bytes.extend_from_slice(&0u64.to_le_bytes()); // elapsed_ms
    bytes.push(0); // cancelled
    bytes.extend_from_slice(&0u64.to_le_bytes()); // permission errors
    bytes.extend_from_slice(&0u64.to_le_bytes()); // skipped links
    bytes.extend_from_slice(&1_000_000u32.to_le_bytes()); // impossible count
    std::fs::write(&path, bytes).unwrap();
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn foreign_files_are_rejected() {
    let path = temp_path("bad");
    std::fs::write(&path, b"not a snapshot").unwrap();
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn a_bare_filename_needs_no_parent_directory() {
    use super::write::ensure_parent;

    assert!(ensure_parent(Path::new("snapshot.shc")).is_ok());
}
