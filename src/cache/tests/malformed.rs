//! Synthetic snapshots that exercise the loader's node-record validation.

use super::*;

fn snapshot_with_nodes(root: u32, nodes: &[(i32, bool)]) -> Vec<u8> {
    let named: Vec<(i32, bool, &str)> = nodes
        .iter()
        .map(|&(parent, is_dir)| (parent, is_dir, ""))
        .collect();
    snapshot_with_names(root, &named)
}

fn snapshot_with_names(root: u32, nodes: &[(i32, bool, &str)]) -> Vec<u8> {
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
    for (parent, is_dir, name) in nodes {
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
        bytes.extend_from_slice(&(name.len() as u32).to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
    }
    bytes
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
fn node_names_cannot_escape_the_tree() {
    // `Tree::path_of` pushes names onto `root_path`; a crafted snapshot must
    // not be able to inject separators or `..` into displayed/revealed paths.
    for bad in ["..", ".", "sub/evil", "sub\\evil", "a\0b"] {
        let path = write_temp(
            "bad-name",
            &snapshot_with_names(0, &[(-1, true, "C:\\demo"), (0, true, bad)]),
        );
        assert!(load(&path).is_err(), "name {bad:?} must be rejected");
        std::fs::remove_file(&path).ok();
    }
    // The root's *name* is a display path, so separators are legitimate there.
    let path = write_temp(
        "root-name",
        &snapshot_with_names(0, &[(-1, true, "C:\\demo")]),
    );
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.node(loaded.root).name, "C:\\demo");
    std::fs::remove_file(&path).ok();
}
