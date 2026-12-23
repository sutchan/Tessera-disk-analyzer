//! Rectangle layout for the treemap. Kept separate from painting so the
//! ≤200-line source rule stays satisfied and layout can be tested alone.

use eframe::egui::{self, Rect};
use tessera::model::NodeId;
use tessera::treemap::squarify;

use super::{DrawnTile, Input, LayoutStats, MAX_RECTS};

/// Recomputes tile rectangles for `area`. Call only when the focus, filter,
/// depth limit, content_version or area actually changed.
pub fn layout(area: Rect, input: &Input<'_>, tiles: &mut Vec<DrawnTile>) -> LayoutStats {
    tiles.clear();
    if !input.tree.contains(input.focus) {
        return LayoutStats::default();
    }
    // A file used as the scan root has no children to subdivide. Paint it as
    // one tile covering the canvas instead of returning an empty layout.
    if !input.tree.node(input.focus).is_dir() {
        if area.width() >= 2.0 && area.height() >= 2.0 {
            tiles.push(DrawnTile {
                id: input.focus,
                rect: area,
                exhausted: false,
            });
        }
        return LayoutStats {
            drawn: tiles.len(),
            omitted_nodes: 0,
            omitted_bytes: 0,
        };
    }
    let mut ctx = LayoutCtx {
        tree: input.tree,
        filtered: input.filtered,
        filter_active: input.filter_active,
        depth_limit: input.depth_limit,
        tiles,
        budget: MAX_RECTS,
        omitted_nodes: 0,
        omitted_bytes: 0,
    };
    ctx.draw_children(input.focus, area, 0);
    LayoutStats {
        drawn: ctx.tiles.len(),
        omitted_nodes: ctx.omitted_nodes,
        omitted_bytes: ctx.omitted_bytes,
    }
}

struct LayoutCtx<'a> {
    tree: &'a tessera::model::Tree,
    filtered: &'a [u64],
    filter_active: bool,
    depth_limit: u8,
    tiles: &'a mut Vec<DrawnTile>,
    budget: usize,
    omitted_nodes: u64,
    omitted_bytes: u64,
}

impl LayoutCtx<'_> {
    fn count_omitted(&mut self, parent: NodeId) {
        for id in self.tree.children(parent) {
            let weight = self.weight(*id);
            if weight > 0 {
                self.omitted_nodes += 1;
                self.omitted_bytes = self.omitted_bytes.saturating_add(weight);
            }
        }
    }

    fn weight(&self, id: NodeId) -> u64 {
        let size = self.tree.nodes.get(id as usize).map_or(0, |node| node.size);
        if self.filter_active && self.filtered.get(id as usize).copied().unwrap_or(0) == 0 {
            return 0;
        }
        size
    }

    fn draw_children(&mut self, parent: NodeId, area: Rect, depth: u8) {
        if self.budget == 0 || area.width() < 2.0 || area.height() < 2.0 {
            self.count_omitted(parent);
            return;
        }
        let mut items: Vec<(NodeId, u64)> = self
            .tree
            .children(parent)
            .iter()
            .filter_map(|id| {
                let weight = self.weight(*id);
                if weight == 0 {
                    None
                } else {
                    Some((*id, weight))
                }
            })
            .collect();
        if items.is_empty() {
            return;
        }
        // Only the largest remaining slots can be painted. Partitioning first
        // avoids building a rectangle for every child of a million-file folder;
        // the rest are already reported as omitted below.
        if items.len() > self.budget {
            let keep = self.budget.max(1);
            items.select_nth_unstable_by(keep, |a, b| b.1.cmp(&a.1));
            let rest = items.split_off(keep);
            self.omitted_nodes = self.omitted_nodes.saturating_add(rest.len() as u64);
            for (_, weight) in rest {
                self.omitted_bytes = self.omitted_bytes.saturating_add(weight);
            }
        }
        // squarify 内部已按权重降序排序，这里不再重复排一次（大目录切换时每层都省下 O(k log k)）。

        let mut layout_tiles = Vec::new();
        squarify(
            &items,
            area.min.x,
            area.min.y,
            area.width(),
            area.height(),
            &mut layout_tiles,
        );

        for tile in layout_tiles {
            if self.budget == 0 {
                self.omitted_nodes += 1;
                self.omitted_bytes = self.omitted_bytes.saturating_add(self.weight(tile.id));
                continue;
            }
            let rect = Rect::from_min_size(egui::pos2(tile.x, tile.y), egui::vec2(tile.w, tile.h));
            if rect.width() < 2.0 || rect.height() < 2.0 {
                self.omitted_nodes += 1;
                self.omitted_bytes = self.omitted_bytes.saturating_add(self.weight(tile.id));
                continue;
            }
            let id = tile.id;
            let is_dir = self.tree.node(id).is_dir();
            self.budget -= 1;
            let index = self.tiles.len();
            self.tiles.push(DrawnTile {
                id,
                rect,
                exhausted: false,
            });

            if !is_dir {
                continue;
            }
            let content = super::paint::dir_content(rect);
            let can_descend = depth + 1 < self.depth_limit
                && !self.tree.node(id).children.is_empty()
                && content.width() >= 4.0
                && content.height() >= 4.0;
            if can_descend {
                self.draw_children(id, content, depth + 1);
            } else {
                self.tiles[index].exhausted = true;
            }
        }
    }
}
