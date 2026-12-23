//! Snapshot serialization: write a tree to a temp sibling and rename it into
//! place so a crash cannot truncate the previous snapshot.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::model::{NodeKind, Tree};

use super::{category_index_codec, write_string, write_u32, write_u64, MAGIC, MAX_NODES, VERSION};

/// Serializes the per-process temp names so two writers in the same process
/// cannot collide either.
static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Writes through a sibling temp file and renames it into place, so a crash
/// cannot truncate the previous snapshot mid-stream.
pub fn save(tree: &Tree, path: &Path) -> io::Result<u64> {
    ensure_parent(path)?;
    // The temp name is unique per writer: two independent processes (two app
    // instances, or the GUI next to a CLI run) must never interleave bytes into
    // one shared temp file and install the mixture.
    let tmp = temp_sibling(path);
    let bytes = match save_to(tree, &tmp) {
        Ok(bytes) => bytes,
        Err(err) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
    };
    // Shared backup/rollback policy: a failed replacement never removes the
    // previous snapshot before the new one is safely installed. `commit_file`
    // leaves the temp file behind on failure, so clean it up here.
    if let Err(err) = crate::persist::commit_file(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(bytes)
}

fn temp_sibling(path: &Path) -> PathBuf {
    let seq = SAVE_SEQ.fetch_add(1, Ordering::Relaxed);
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".{}-{}.tmp", std::process::id(), seq));
    PathBuf::from(name)
}

/// Creates the snapshot's parent directory when it has a real path component.
/// `Path::parent` returns `Some("")` for a bare file name, and creating an
/// empty path would fail on every platform.
pub(super) fn ensure_parent(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => std::fs::create_dir_all(parent),
        _ => Ok(()),
    }
}

fn save_to(tree: &Tree, path: &Path) -> io::Result<u64> {
    // The reader refuses larger counts, so never write a file it cannot load.
    if tree.nodes.len() > MAX_NODES as usize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot has more nodes than the cache format allows",
        ));
    }
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(MAGIC)?;
    write_u32(&mut out, VERSION)?;
    write_u32(&mut out, tree.root)?;
    write_string(&mut out, &tree.root_path.to_string_lossy())?;
    write_u64(&mut out, tree.scanned_at)?;
    write_u64(&mut out, tree.elapsed_ms)?;
    out.write_all(&[u8::from(tree.cancelled)])?;
    write_u64(&mut out, tree.permission_errors)?;
    write_u64(&mut out, tree.skipped_links)?;
    write_u32(&mut out, tree.nodes.len() as u32)?;

    for node in &tree.nodes {
        out.write_all(&encode_parent(node.parent)?.to_le_bytes())?;
        out.write_all(&[u8::from(node.kind == NodeKind::Dir)])?;
        out.write_all(&[category_index_codec(node.category)])?;
        out.write_all(&node.depth.to_le_bytes())?;
        write_u64(&mut out, node.size)?;
        write_u64(&mut out, node.own_size)?;
        write_u64(&mut out, node.files)?;
        write_u64(&mut out, node.dirs)?;
        write_u32(&mut out, node.errors)?;
        write_u32(&mut out, node.streams)?;
        write_u64(&mut out, node.stream_bytes)?;
        write_string(&mut out, &node.name)?;
    }
    out.flush()?;
    Ok(std::fs::metadata(path).map(|m| m.len()).unwrap_or(0))
}

/// Parent ids use a signed 32-bit sentinel (`-1` = none); casting a large
/// `NodeId` would wrap negative and turn a child into a second root on load.
fn encode_parent(parent: Option<u32>) -> io::Result<i32> {
    match parent {
        None => Ok(-1),
        Some(id) if id <= i32::MAX as u32 => Ok(id as i32),
        Some(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot parent id exceeds the format limit",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_ids_stay_within_the_signed_format() {
        assert_eq!(encode_parent(None).unwrap(), -1);
        assert_eq!(encode_parent(Some(7)).unwrap(), 7);
        assert!(encode_parent(Some(i32::MAX as u32 + 1)).is_err());
        assert!(encode_parent(Some(u32::MAX)).is_err());
    }
}
