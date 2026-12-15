use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::{Component, Path};

use super::Tree;
use crate::model::{category_index, NodeId};

impl Tree {
    /// Largest files in the tree, at most `limit` entries.
    pub fn largest_files(&self, limit: usize) -> Vec<NodeId> {
        if limit == 0 {
            return Vec::new();
        }
        let mut heap: BinaryHeap<Reverse<(u64, NodeId)>> = BinaryHeap::new();
        for (idx, node) in self.nodes.iter().enumerate() {
            if node.kind.is_dir() || node.size == 0 {
                continue;
            }
            let item = Reverse((node.size, idx as NodeId));
            if heap.len() < limit {
                heap.push(item);
            } else if let Some(&Reverse((smallest, _))) = heap.peek() {
                if node.size > smallest {
                    heap.pop();
                    heap.push(item);
                }
            }
        }
        let mut out: Vec<(u64, NodeId)> = heap
            .into_iter()
            .map(|Reverse((size, id))| (size, id))
            .collect();
        out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        out.into_iter().map(|(_, id)| id).collect()
    }

    /// Total bytes per file category across the tree.
    pub fn category_totals(&self) -> [u64; 9] {
        let mut totals = [0u64; 9];
        for node in &self.nodes {
            if !node.kind.is_dir() {
                let slot = &mut totals[category_index(node.category)];
                *slot = slot.saturating_add(node.size);
            }
        }
        totals
    }

    /// Resolve an absolute path to a node, walking down from the root by name.
    /// Returns `None` when the path lies outside this tree or no longer exists.
    pub fn find_path(&self, path: &Path) -> Option<NodeId> {
        let mut cur = self.root;
        let relative = path.strip_prefix(&self.root_path).ok()?;
        for component in relative.components() {
            let Component::Normal(name) = component else {
                continue;
            };
            let name = name.to_str()?;
            cur = self
                .node(cur)
                .children
                .iter()
                .copied()
                .find(|&child| self.node(child).name == name)?;
        }
        Some(cur)
    }
}
