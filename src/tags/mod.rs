//! User-defined color tags: a label, a color and a filter expression.
//!
//! Tags are matched per node with the same syntax as the filter box, then
//! propagated to ancestors so a folder lights up when it contains tagged
//! content. The set is small on purpose (8 slots, one bit each) and persisted
//! as a plain text file — no serde, no config database.

use std::collections::HashSet;

use crate::filter::Filter;
use crate::model::{Node, Tree};

pub const MAX_TAGS: usize = 8;

/// Tag colors offered in the picker; chosen to stay distinct from the file
/// category palette.
pub const COLORS: [u32; 8] = [
    0x8b6cf0, // violet
    0xd9646d, // red
    0xf2b84b, // amber
    0x2fb3a6, // teal
    0x4f8cff, // blue
    0x7fb46b, // green
    0xd98adf, // pink
    0xcf8a4f, // orange
];

#[derive(Clone, Debug)]
pub struct Tag {
    pub label: String,
    /// Packed `0xRRGGBB`.
    pub color: u32,
    pub filter: Filter,
}

impl Tag {
    pub fn new(label: impl Into<String>, color: u32, rule: &str) -> Self {
        Self {
            label: label.into(),
            color: color & 0x00ff_ffff,
            filter: Filter::parse(rule),
        }
    }

    pub fn rule(&self) -> &str {
        self.filter.raw.trim()
    }

    pub fn matches(&self, node: &Node) -> bool {
        !self.filter.is_empty() && self.filter.matches(node)
    }
}

#[derive(Clone, Debug, Default)]
pub struct TagSet {
    tags: Vec<Tag>,
}

impl TagSet {
    /// Read-only view of the configured tags. The backing slot count is
    /// capped by [`MAX_TAGS`] through [`TagSet::add`]; callers cannot push
    /// extra tags and corrupt the `u16` hit mask.
    pub fn tags(&self) -> &[Tag] {
        &self.tags
    }

    pub fn tag(&self, index: usize) -> Option<&Tag> {
        self.tags.get(index)
    }

    pub fn len(&self) -> usize {
        self.tags.len()
    }

    /// Test-only escape hatch to simulate a hand-built set and prove that the
    /// `hits()` mask guard survives even if a future constructor misbehaves.
    #[cfg(test)]
    pub(super) fn push_unchecked(&mut self, tag: Tag) {
        self.tags.push(tag);
    }

    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    pub fn full(&self) -> bool {
        self.tags.len() >= MAX_TAGS
    }

    pub fn add(&mut self, tag: Tag) -> bool {
        let label = tag.label.trim();
        if self.full()
            || label.is_empty()
            || tag.rule().is_empty()
            || !valid_field(label)
            || !valid_field(tag.rule())
        {
            return false;
        }
        self.tags.push(tag);
        true
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.tags.len() {
            self.tags.remove(index);
        }
    }

    /// Bitmask per node: bit `i` means tag `i` matches this node or one of its
    /// descendants. Folders therefore inherit the tags of their contents.
    pub fn hits(&self, tree: &Tree) -> Vec<u16> {
        let mut masks = vec![0u16; tree.nodes.len()];
        if self.tags.is_empty() {
            return masks;
        }
        // A hand-built tree could contain a cycle; visit each id only once so a
        // malformed structure cannot make this walk grow without bound.
        let mut seen: HashSet<u32> = HashSet::new();
        let mut stack: Vec<(u32, bool)> = vec![(tree.root, false)];
        while let Some((id, visited)) = stack.pop() {
            if visited {
                let mut mask = 0u16;
                for child in tree.children(id) {
                    mask |= masks[*child as usize];
                }
                masks[id as usize] |= mask;
            } else if seen.insert(id) {
                stack.push((id, true));
                for child in tree.children(id) {
                    if !seen.contains(child) {
                        stack.push((*child, false));
                    }
                }
                let node = tree.node(id);
                let mut mask = 0u16;
                for (index, tag) in self.tags.iter().enumerate() {
                    // A hand-built set could exceed MAX_TAGS; ignore the extra
                    // slots instead of shifting a u16 by 16 or more.
                    if index >= MAX_TAGS {
                        break;
                    }
                    if tag.matches(node) {
                        mask |= 1 << index;
                    }
                }
                masks[id as usize] |= mask;
            }
        }
        masks
    }
}

fn valid_field(value: &str) -> bool {
    !value
        .chars()
        .any(|ch| ch == '|' || ch == '\n' || ch == '\r')
}

mod config;
mod store;
pub use config::{config_dir, config_path};

#[cfg(test)]
mod tests;
