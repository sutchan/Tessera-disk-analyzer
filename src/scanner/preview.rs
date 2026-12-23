//! Shallow, live view of a running scan.
//!
//! The worker owns one append-only node arena. Building a full `Tree` clone on
//! every UI frame would be wasteful, so this module keeps directories down to a
//! few levels and folds every discovered file byte into its nearest visible
//! ancestor. The UI can therefore show growing directory tiles while the scan
//! is still walking deeper folders.

use std::path::Path;
use std::sync::atomic::Ordering;

use crate::format::unix_now;
use crate::model::{Node, NodeId, Tree};

use super::{lock, Shared};

/// How many directory levels stay individually visible in a live preview.
const MAX_DIR_DEPTH: u16 = 3;
/// Individual files are only useful near the top; deeper files are aggregated.
const MAX_FILE_DEPTH: u16 = 4;
/// Hard cap so a pathological tree cannot make previews expensive.
const MAX_PREVIEW_NODES: usize = 12_000;

pub(super) fn build(shared: &Shared, root_path: &Path) -> Option<Tree> {
    let nodes = lock(&shared.nodes);
    build_from(
        &nodes,
        root_path,
        shared.started.elapsed().as_millis() as u64,
        shared.errors.load(Ordering::Relaxed),
        shared.skipped_links.load(Ordering::Relaxed),
        shared.cancel.load(Ordering::Relaxed),
    )
}

fn build_from(
    nodes: &[Node],
    root_path: &Path,
    elapsed_ms: u64,
    errors: u64,
    skipped_links: u64,
    cancelled: bool,
) -> Option<Tree> {
    if nodes.is_empty() {
        return None;
    }
    let root_index = nodes.iter().position(|node| node.parent.is_none())?;
    let mut ids: Vec<Option<NodeId>> = vec![None; nodes.len()];
    let mut owners: Vec<NodeId> = vec![0; nodes.len()];
    let mut out: Vec<Node> = Vec::new();
    let mut parents: Vec<Option<NodeId>> = Vec::new();
    let mut folded: Vec<u64> = Vec::new();
    let mut folded_files: Vec<u64> = Vec::new();
    let mut folded_dirs: Vec<u64> = Vec::new();
    let mut folded_errors: Vec<u32> = Vec::new();
    let mut folded_streams: Vec<u32> = Vec::new();
    let mut folded_stream_bytes: Vec<u64> = Vec::new();

    for (index, node) in nodes.iter().enumerate() {
        let parent_owner = node
            .parent
            .and_then(|parent| owners.get(parent as usize).copied())
            .unwrap_or(0);
        let is_root = index == root_index;
        let include = is_root
            || node.is_dir() && node.depth <= MAX_DIR_DEPTH
            || !node.is_dir()
                && node.depth <= MAX_FILE_DEPTH
                && node
                    .parent
                    .and_then(|parent| ids.get(parent as usize).copied().flatten())
                    .is_some();
        if include && out.len() < MAX_PREVIEW_NODES {
            let id = out.len() as NodeId;
            ids[index] = Some(id);
            owners[index] = id;
            let mut copy = node.clone();
            copy.children.clear();
            if copy.is_dir() {
                copy.own_size = 0;
            }
            parents.push(if is_root { None } else { Some(parent_owner) });
            folded.push(0);
            folded_files.push(0);
            folded_dirs.push(0);
            folded_errors.push(0);
            folded_streams.push(0);
            folded_stream_bytes.push(0);
            out.push(copy);
        } else {
            owners[index] = parent_owner;
            if node.is_dir() {
                folded_dirs[parent_owner as usize] =
                    folded_dirs[parent_owner as usize].saturating_add(1);
            } else {
                folded[parent_owner as usize] =
                    folded[parent_owner as usize].saturating_add(node.size);
                folded_files[parent_owner as usize] =
                    folded_files[parent_owner as usize].saturating_add(1);
                folded_streams[parent_owner as usize] =
                    folded_streams[parent_owner as usize].saturating_add(node.streams);
                folded_stream_bytes[parent_owner as usize] =
                    folded_stream_bytes[parent_owner as usize].saturating_add(node.stream_bytes);
            }
            folded_errors[parent_owner as usize] =
                folded_errors[parent_owner as usize].saturating_add(node.errors);
        }
    }

    for index in 1..out.len() {
        let parent = parents[index].unwrap_or(0);
        out[index].parent = Some(parent);
    }
    for index in 1..out.len() {
        let parent = out[index].parent.unwrap_or(0) as usize;
        out[parent].children.push(index as NodeId);
    }
    for (index, bytes) in folded.into_iter().enumerate() {
        if out[index].is_dir() {
            out[index].own_size = bytes;
        }
    }

    // Every parent was appended before its children, so a reverse pass is a
    // valid bottom-up aggregation without recursion.
    for index in (0..out.len()).rev() {
        let mut size = out[index].own_size;
        let mut files: u64 = if out[index].is_dir() {
            folded_files[index]
        } else {
            1 + folded_files[index]
        };
        let mut dirs: u64 = if out[index].is_dir() {
            1 + folded_dirs[index]
        } else {
            folded_dirs[index]
        };
        let mut errors = out[index].errors.saturating_add(folded_errors[index]);
        let mut streams = out[index].streams.saturating_add(folded_streams[index]);
        let mut stream_bytes = out[index]
            .stream_bytes
            .saturating_add(folded_stream_bytes[index]);
        // Children are rebuilt from `parents` below, so the list can be read
        // in place; cloning it here allocated once per preview node per frame.
        for &child in &out[index].children {
            let child = &out[child as usize];
            size = size.saturating_add(child.size);
            files = files.saturating_add(child.files);
            dirs = dirs.saturating_add(child.dirs);
            errors = errors.saturating_add(child.errors);
            streams = streams.saturating_add(child.streams);
            stream_bytes = stream_bytes.saturating_add(child.stream_bytes);
        }
        let node = &mut out[index];
        node.size = size;
        node.files = files;
        node.dirs = dirs;
        node.errors = errors;
        node.streams = streams;
        node.stream_bytes = stream_bytes;
    }
    for index in 0..out.len() {
        let mut children = std::mem::take(&mut out[index].children);
        children.sort_by(|a, b| {
            let left = &out[*a as usize];
            let right = &out[*b as usize];
            right
                .size
                .cmp(&left.size)
                .then_with(|| left.name.cmp(&right.name))
        });
        out[index].children = children;
    }

    let root = ids[root_index].unwrap_or(0);
    Some(Tree {
        nodes: out,
        root,
        root_path: root_path.to_path_buf(),
        scanned_at: unix_now(),
        elapsed_ms,
        // A preview of a scan that is being cancelled is a partial result;
        // keep the flag so callers cannot mistake it for a completed tree.
        cancelled,
        permission_errors: errors,
        skipped_links,
    })
}

#[cfg(test)]
mod tests;
