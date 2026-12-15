use std::collections::HashSet;
use std::path::PathBuf;

use super::kinds::NodeId;
use super::node::Node;

mod lookup;

#[derive(Clone, Debug)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub root: NodeId,
    pub root_path: PathBuf,
    /// Unix seconds when the scan finished.
    pub scanned_at: u64,
    pub elapsed_ms: u64,
    pub cancelled: bool,
    pub permission_errors: u64,
    pub skipped_links: u64,
}

impl Tree {
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    /// Whether `id` addresses a node in this tree.
    pub fn contains(&self, id: NodeId) -> bool {
        (id as usize) < self.nodes.len()
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        &self.nodes[id as usize].children
    }

    pub fn total_size(&self) -> u64 {
        self.node(self.root).size
    }

    pub fn total_files(&self) -> u64 {
        self.node(self.root).files
    }

    pub fn total_dirs(&self) -> u64 {
        self.node(self.root).dirs
    }

    pub fn total_streams(&self) -> u32 {
        self.node(self.root).streams
    }

    pub fn total_stream_bytes(&self) -> u64 {
        self.node(self.root).stream_bytes
    }

    /// Absolute path of any node, reconstructed by walking up to the root.
    pub fn path_of(&self, id: NodeId) -> PathBuf {
        if id == self.root {
            return self.root_path.clone();
        }
        let mut names: Vec<&str> = Vec::new();
        let mut cur = id;
        // A malformed tree could in theory point a parent back into its own
        // subtree; cap the walk at the node count instead of looping forever.
        while names.len() < self.nodes.len() {
            let node = self.node(cur);
            names.push(node.name.as_str());
            match node.parent {
                Some(parent) if parent != self.root => cur = parent,
                Some(_) | None => break,
            }
        }
        let mut path = self.root_path.clone();
        for name in names.iter().rev() {
            path.push(name);
        }
        path
    }

    pub fn path_string(&self, id: NodeId) -> String {
        self.path_of(id).to_string_lossy().into_owned()
    }

    /// Depth-first list of ancestors, root first, excluding `id` itself.
    pub fn ancestors(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut cur = id;
        while let Some(parent) = self.node(cur).parent {
            if out.len() >= self.nodes.len() {
                break;
            }
            out.push(parent);
            cur = parent;
        }
        out.reverse();
        out
    }

    /// Aggregate child sizes into their parents, bottom-up, without recursion.
    pub fn finalize(&mut self) {
        let mut stack: Vec<(NodeId, bool)> = vec![(self.root, false)];
        // A hand-built Tree may contain a cycle; visit each id only once so a
        // malformed node list cannot make this walk grow without bound.
        let mut seen: HashSet<NodeId> = HashSet::new();
        while let Some((id, visited)) = stack.pop() {
            if visited {
                let mut size = self.node(id).own_size;
                let mut files: u64 = if self.node(id).is_dir() { 0 } else { 1 };
                let mut dirs: u64 = if self.node(id).is_dir() { 1 } else { 0 };
                let mut errors = self.node(id).errors;
                let mut streams = self.node(id).streams;
                let mut stream_bytes = self.node(id).stream_bytes;
                // Every child has already been finalized by the time this
                // marker is popped, so the list can be read in place. Cloning
                // it here allocated once per directory at peak tree size.
                for &child in &self.node(id).children {
                    let c = self.node(child);
                    size = size.saturating_add(c.size);
                    files = files.saturating_add(c.files);
                    dirs = dirs.saturating_add(c.dirs);
                    errors = errors.saturating_add(c.errors);
                    streams = streams.saturating_add(c.streams);
                    stream_bytes = stream_bytes.saturating_add(c.stream_bytes);
                }
                let node = &mut self.nodes[id as usize];
                node.size = size;
                node.files = files;
                node.dirs = dirs;
                node.errors = errors;
                node.streams = streams;
                node.stream_bytes = stream_bytes;
            } else if seen.insert(id) {
                stack.push((id, true));
                for &child in &self.node(id).children {
                    if !seen.contains(&child) {
                        stack.push((child, false));
                    }
                }
                if self.node(id).is_dir() {
                    // own_size for folders = sum of directly attached files,
                    // which is already included in children sizes.
                    self.nodes[id as usize].own_size = 0;
                }
            }
        }
        self.sort();
    }

    /// Sort every child list by size (descending), name as tie-breaker.
    pub fn sort(&mut self) {
        let nodes = &mut self.nodes;
        for i in 0..nodes.len() {
            let mut kids = std::mem::take(&mut nodes[i].children);
            kids.sort_by(|a, b| {
                let na = &nodes[*a as usize];
                let nb = &nodes[*b as usize];
                nb.size.cmp(&na.size).then_with(|| na.name.cmp(&nb.name))
            });
            nodes[i].children = kids;
        }
    }
}
