//! Snapshot cache: persist a finished scan so the next launch can show it
//! without walking the disk again.
//!
//! The format is a small little-endian binary stream rather than JSON: a
//! million-node tree would be several hundred megabytes as text, and loading
//! it back should stay in the tens of milliseconds.
//!
//! Snapshots are a convenience, not a substitute for a scan: file contents can
//! change without touching directory timestamps, so the UI labels a restored
//! tree as a snapshot and keeps "Rescan" one click away.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use crate::model::{Node, NodeKind, Tree};

const MAGIC: &[u8; 4] = b"TSC1";
const VERSION: u32 = 1;
/// Refuse absurd node counts so a corrupted header cannot allocate gigabytes.
const MAX_NODES: u32 = 20_000_000;
/// One node on disk is at least 60 bytes (fixed fields + empty name length).
const MIN_NODE_BYTES: u64 = 60;
/// Names are file-system names, not arbitrary blobs. Root paths can be longer
/// than a single component, so allow up to 64 KiB.
const MAX_NAME_BYTES: usize = 65_536;

/// Where the most recent scan is kept between sessions.
pub fn default_path() -> PathBuf {
    crate::tags::config_dir().join("last-scan.shc")
}

mod write;
pub use write::save;

pub fn load(path: &Path) -> io::Result<Tree> {
    let file_len = std::fs::metadata(path)?.len();
    let mut input = BufReader::new(File::open(path)?);
    let mut magic = [0u8; 4];
    input.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a Tessera snapshot",
        ));
    }
    if read_u32(&mut input)? != VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot version is not supported",
        ));
    }
    let root = read_u32(&mut input)?;
    let root_path = PathBuf::from(read_string(&mut input)?);
    let scanned_at = read_u64(&mut input)?;
    let elapsed_ms = read_u64(&mut input)?;
    let mut cancelled = [0u8; 1];
    input.read_exact(&mut cancelled)?;
    let permission_errors = read_u64(&mut input)?;
    let skipped_links = read_u64(&mut input)?;
    let count = read_u32(&mut input)?;
    if count == 0 || root != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot must start with a single root node",
        ));
    }
    // Fixed header before the first node: magic + version + root id + scanned_at
    // + elapsed + cancelled flag + permission_errors + skipped_links + count,
    // plus the u32 length prefix and UTF-8 bytes of the root path. Node records
    // are at least 60 bytes, so use a conservative bound that accounts for the
    // actual root path length; a corrupt count must not reserve gigabytes early.
    let header_len = 53u64.saturating_add(root_path.as_os_str().len() as u64);
    let max_by_len = file_len.saturating_sub(header_len) / MIN_NODE_BYTES;
    if count > MAX_NODES || u64::from(count) > max_by_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot claims more nodes than its file can hold",
        ));
    }

    let mut nodes: Vec<Node> = Vec::with_capacity((count as usize).min(1_000_000));
    for index in 0..count {
        let parent = read_i32(&mut input)?;
        let parent = if parent < 0 {
            None
        } else if (parent as u32) < index {
            Some(parent as u32)
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "snapshot parent is out of order",
            ));
        };
        if (index == 0 && parent.is_some()) || (index != 0 && parent.is_none()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "snapshot must contain exactly one parentless root",
            ));
        }
        let mut kind = [0u8; 1];
        input.read_exact(&mut kind)?;
        let mut category = [0u8; 1];
        input.read_exact(&mut category)?;
        let depth = read_u16(&mut input)?;
        let size = read_u64(&mut input)?;
        let own_size = read_u64(&mut input)?;
        let files = read_u64(&mut input)?;
        let dirs = read_u64(&mut input)?;
        let errors = read_u32(&mut input)?;
        let streams = read_u32(&mut input)?;
        let stream_bytes = read_u64(&mut input)?;
        let name = read_string(&mut input)?;
        // Names are appended to `root_path` by `Tree::path_of`. The root's name
        // is a display path (it may contain separators), but every other name
        // must be a single path component: otherwise a crafted snapshot could
        // make reports and the file manager point outside the scanned tree.
        // Both separators are checked explicitly: `std::path::is_separator` is
        // platform-specific, but a snapshot can be opened on another platform.
        if name.contains('\0')
            || (index != 0
                && (name == "." || name == ".." || name.chars().any(|ch| ch == '/' || ch == '\\')))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "snapshot node name is not a single path component",
            ));
        }

        let mut node = Node::dir(name, parent, depth);
        node.kind = if kind[0] != 0 {
            NodeKind::Dir
        } else {
            NodeKind::File
        };
        node.category = category_from_index(category[0]);
        node.size = size;
        node.own_size = own_size;
        node.files = files;
        node.dirs = dirs;
        node.errors = errors;
        node.streams = streams;
        node.stream_bytes = stream_bytes;
        nodes.push(node);
    }
    for index in 0..nodes.len() {
        if let Some(parent) = nodes[index].parent {
            let parent = parent as usize;
            if !nodes[parent].is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "snapshot parent is not a directory",
                ));
            }
            nodes[parent].children.push(index as u32);
        }
    }

    let mut tree = Tree {
        nodes,
        root,
        root_path,
        scanned_at,
        elapsed_ms,
        cancelled: cancelled[0] != 0,
        permission_errors,
        skipped_links,
    };
    if tree.root as usize >= tree.nodes.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "snapshot root is missing",
        ));
    }
    tree.sort();
    Ok(tree)
}

mod codec;
use codec::*;

#[cfg(test)]
mod tests;
