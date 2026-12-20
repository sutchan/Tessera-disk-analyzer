use crate::model::Category;

use super::*;
use crate::model::Node;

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
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "tessera-cache-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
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
    let path = std::env::temp_dir().join(format!(
        "tessera-cache-long-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    save(&tree, &path).unwrap();
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.root_path, tree.root_path);
    std::fs::remove_file(&path).ok();
}

#[test]
fn oversized_headers_are_rejected_without_allocating() {
    let path = std::env::temp_dir().join(format!(
        "tessera-cache-count-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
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
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "tessera-cache-bad-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, b"not a snapshot").unwrap();
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

fn snapshot_with_nodes(root: u32, nodes: &[(i32, bool)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&root.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes()); // empty root path
    bytes.extend_from_slice(&0u64.to_le_bytes()); // scanned_at
    bytes.extend_from_slice(&0u64.to_le_bytes()); // elapsed_ms
    bytes.push(0);
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&(nodes.len() as u32).to_le_bytes());
    for (parent, is_dir) in nodes {
        bytes.extend_from_slice(&parent.to_le_bytes());
        bytes.push(u8::from(*is_dir));
        bytes.push(0);
        bytes.extend_from_slice(&0u16.to_le_bytes());
        for _ in 0..4 {
            bytes.extend_from_slice(&0u64.to_le_bytes());
        }
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes()); // empty name
    }
    bytes
}

fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "tessera-cache-{name}-{}.shc",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn non_zero_root_is_rejected() {
    let path = write_temp("root", &snapshot_with_nodes(1, &[(-1, true)]));
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn root_must_be_parentless() {
    let path = write_temp("parent", &snapshot_with_nodes(0, &[(0, true)]));
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn a_file_cannot_be_a_parent() {
    let path = write_temp(
        "file-parent",
        &snapshot_with_nodes(0, &[(-1, true), (0, false), (1, true)]),
    );
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn a_single_root_snapshot_is_valid() {
    let path = write_temp("single", &snapshot_with_nodes(0, &[(-1, true)]));
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.nodes.len(), 1);
    assert_eq!(loaded.root, 0);
    std::fs::remove_file(&path).ok();
}

#[test]
fn a_bare_filename_needs_no_parent_directory() {
    use super::write::ensure_parent;

    assert!(ensure_parent(Path::new("snapshot.shc")).is_ok());
}
