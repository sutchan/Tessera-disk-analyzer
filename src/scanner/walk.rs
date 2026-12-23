use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use crate::model::{extension_of, Category, Node, NodeId};

use super::consts::{JOIN_MAX_DEPTH, JOIN_SPLIT_MIN};
use super::platform::same_device;
use super::state::Context;
use super::{lock, Shared};

pub(super) fn scan_dir(shared: &Shared, path: &Path, dir_id: NodeId, depth: u16, ctx: &Context) {
    if shared.cancelled() {
        return;
    }

    let read = match fs::read_dir(path) {
        Ok(read) => read,
        Err(err) => {
            shared.record_error(path, &err);
            let mut nodes = lock(&shared.nodes);
            if let Some(node) = nodes.get_mut(dir_id as usize) {
                node.errors = node.errors.saturating_add(1);
            }
            // The directory node exists and `finalize` will count it, so the
            // live progress counter must count it too even though read_dir
            // failed. Otherwise progress.dirs under-reports the final tree.
            shared.dirs.fetch_add(1, Ordering::Relaxed);
            return;
        }
    };

    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<(String, u64, Category, u32, u64)> = Vec::new();
    let mut local_errors = 0u32;

    for entry in read {
        if shared.cancelled() {
            return;
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                local_errors = local_errors.saturating_add(1);
                shared.record_error(path, &err);
                continue;
            }
        };
        let file_name = entry.file_name();
        let name = match file_name.to_str() {
            Some(name) => name.to_string(),
            None => {
                local_errors = local_errors.saturating_add(1);
                shared.record_error(
                    &entry.path(),
                    &io::Error::new(
                        io::ErrorKind::InvalidData,
                        "file name is not valid UTF-8; skipped",
                    ),
                );
                continue;
            }
        };
        if ctx.opts.skip_hidden && name.starts_with('.') {
            continue;
        }
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(err) => {
                local_errors = local_errors.saturating_add(1);
                shared.record_error(&entry.path(), &err);
                continue;
            }
        };
        if file_type.is_symlink() {
            // Never follow links: avoids cycles and double counting.
            shared.skipped_links.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        if file_type.is_dir() {
            if let Some(max) = ctx.opts.max_depth {
                if depth.saturating_add(1) > max {
                    continue;
                }
            }
            // Check every directory, including the root's direct children:
            // `depth == 0` is the root itself, and mounting another filesystem
            // directly below it must still stop the walk.
            if ctx.opts.one_file_system && !same_device(&entry, ctx.root_dev) {
                continue;
            }
            subdirs.push((name, entry.path()));
        } else if file_type.is_file() {
            match entry.metadata() {
                Ok(meta) => {
                    let size = meta.len();
                    let category = Category::from_ext(&extension_of(&name));
                    let (streams, stream_bytes) = if ctx.opts.streams {
                        crate::ads::streams(&entry.path()).unwrap_or((0, 0))
                    } else {
                        (0, 0)
                    };
                    files.push((name, size, category, streams, stream_bytes));
                }
                Err(err) => {
                    local_errors = local_errors.saturating_add(1);
                    shared.record_error(&entry.path(), &err);
                }
            }
        }
    }

    let mut children: Vec<(NodeId, PathBuf)> = Vec::with_capacity(subdirs.len());
    {
        let mut nodes = lock(&shared.nodes);
        let mut ids = Vec::with_capacity(subdirs.len() + files.len());
        for (name, path) in subdirs {
            let id = nodes.len() as NodeId;
            nodes.push(Node::dir(name, Some(dir_id), depth.saturating_add(1)));
            children.push((id, path));
            ids.push(id);
        }
        for (name, size, category, streams, stream_bytes) in files {
            let id = nodes.len() as NodeId;
            let mut node = Node::file(name, Some(dir_id), depth.saturating_add(1), size, category);
            node.streams = streams;
            node.stream_bytes = stream_bytes;
            nodes.push(node);
            ids.push(id);
            shared.bytes.fetch_add(size, Ordering::Relaxed);
            shared.files.fetch_add(1, Ordering::Relaxed);
        }
        nodes[dir_id as usize].children = ids;
        nodes[dir_id as usize].errors = nodes[dir_id as usize].errors.saturating_add(local_errors);
    }

    shared.dirs.fetch_add(1, Ordering::Relaxed);
    if depth <= 3 {
        // Use the same poison-recovery helper as the rest of the scanner:
        // dropping a poisoned guard here would silently freeze the progress
        // text after an unrelated worker panic.
        let mut current = lock(&shared.current);
        *current = path.display().to_string();
    }

    scan_children(shared, &children, depth.saturating_add(1), ctx);
}

pub(super) fn scan_children(
    shared: &Shared,
    children: &[(NodeId, PathBuf)],
    depth: u16,
    ctx: &Context,
) {
    if shared.cancelled() || children.is_empty() {
        return;
    }
    if children.len() < JOIN_SPLIT_MIN || depth > JOIN_MAX_DEPTH {
        for (id, path) in children {
            scan_dir(shared, path, *id, depth, ctx);
        }
        return;
    }
    let mid = children.len() / 2;
    rayon::join(
        || scan_children(shared, &children[..mid], depth, ctx),
        || scan_children(shared, &children[mid..], depth, ctx),
    );
}
