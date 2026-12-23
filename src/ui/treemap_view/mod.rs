//! Treemap painting. Responsibilities stop at pixels: layout comes from
//! `tessera::treemap`, interaction is handled by the app.
//!
//! Layout and painting are separate so the window keeps the previous frame's
//! rectangles while only hover/selection changes instead of repainting all tiles.

use eframe::egui::Rect;
use tessera::model::{NodeId, Tree};
use tessera::tags::TagSet;

/// Maximum rectangles painted per frame. Keeps giant folders fluid; anything
/// beyond this still exists in the tree and the details panel.
const MAX_RECTS: usize = 6000;

#[derive(Clone, Copy, Debug)]
pub struct DrawnTile {
    pub id: NodeId,
    pub rect: Rect,
    /// True when this folder has no painted children (depth limit, empty or
    /// everything filtered out), so its body stays flat.
    pub exhausted: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutStats {
    /// Tiles that made it into the output.
    pub drawn: usize,
    /// Nodes with weight that were not drawn because the budget or area ran out.
    pub omitted_nodes: u64,
    /// Bytes represented by those omitted nodes.
    pub omitted_bytes: u64,
}

pub struct Input<'a> {
    pub tree: &'a Tree,
    pub filtered: &'a [u64],
    pub filter_active: bool,
    pub focus: NodeId,
    pub depth_limit: u8,
    pub tags: &'a TagSet,
    pub tag_hits: &'a [u16],
}

/// Recomputes tile rectangles for `area`. Call only when the focus, filter,
/// depth limit, content_version or area actually changed.
///
/// Implementation lives in `layout.rs`; this module owns the shared types.
pub use layout::layout;

mod layout;
mod paint;

pub use paint::{outline, packed, paint};

#[cfg(test)]
mod tests;
