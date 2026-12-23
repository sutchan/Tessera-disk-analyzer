use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke, StrokeKind};

use tessera::model::NodeId;
use tessera::tags::TagSet;

use super::{DrawnTile, Input};
use crate::ui::text::fit;
use crate::ui::theme::Palette;

/// Paints cached tiles. Colours come from the current palette and tag hits, so
/// theme or tag edits do not require re-layout.
pub fn paint(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, tiles: &[DrawnTile]) {
    for tile in tiles {
        if input.tree.node(tile.id).is_dir() {
            paint_dir(painter, palette, input, tile);
        } else {
            paint_file(painter, palette, input, tile);
        }
    }
    // Folder decorations go last, children first, so they sit on top of the
    // area their content occupies.
    for tile in tiles.iter().rev() {
        if !input.tree.node(tile.id).is_dir() {
            continue;
        }
        let mask = tag_mask(input, tile.id);
        if mask != 0 {
            tag_strip(painter, palette, input, tile.rect, mask);
        }
        let errors = input.tree.node(tile.id).errors;
        if errors > 0 {
            let dot = tile.rect.right_top() + egui::vec2(-5.0, 2.0);
            painter.circle_filled(dot, 2.2, palette.error);
        }
    }
}

fn paint_dir(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, tile: &DrawnTile) {
    let node = input.tree.node(tile.id);
    let rect = tile.rect;
    painter.rect_filled(rect, 1.0, palette.dir_fill);

    if rect.height() >= 24.0 && rect.width() >= 34.0 {
        let header = Rect::from_min_size(rect.min, egui::vec2(rect.width(), 15.0));
        painter.rect_filled(header, 1.0, palette.dir_header);
        let padding = 3.0;
        let size_text = if rect.width() >= 96.0 {
            Some(tessera::format::compact_size(node.size))
        } else {
            None
        };
        let size_width = size_text
            .as_ref()
            .map(|text| text.chars().count() as f32 * 5.4 + 4.0)
            .unwrap_or(0.0);
        let name_max = (rect.width() - padding * 2.0 - size_width).max(4.0);
        painter.text(
            header.min + egui::vec2(padding, 1.0),
            Align2::LEFT_TOP,
            fit(&node.name, name_max, 11.0),
            FontId::proportional(11.0),
            palette.text,
        );
        if let Some(size_text) = size_text {
            painter.text(
                // 与左侧名称同在 header 顶边：用 right_top 而不是 right_bottom，
                // 否则尺寸文字会落到 header 下方、压在子项矩形上。
                header.right_top() + egui::vec2(-padding, 1.0),
                Align2::RIGHT_TOP,
                size_text,
                FontId::proportional(10.0),
                palette.dim,
            );
        }
    }

    if tile.exhausted {
        let content = dir_content(rect);
        if content.width() >= 1.0 && content.height() >= 1.0 {
            painter.rect_filled(content, 0.0, palette.dir_empty);
        }
    }
}

fn paint_file(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, tile: &DrawnTile) {
    let node = input.tree.node(tile.id);
    let rect = tile.rect;
    let mask = tag_mask(input, tile.id);
    let color = if mask != 0 {
        tag_color(palette, input.tags, mask.trailing_zeros() as usize)
    } else {
        palette.category(node.category)
    };
    painter.rect_filled(rect, 1.0, color);

    if rect.width() >= 38.0 && rect.height() >= 15.0 {
        let text_color = palette.on_color(color);
        painter.text(
            rect.min + egui::vec2(3.0, 2.0),
            Align2::LEFT_TOP,
            fit(&node.name, rect.width() - 6.0, 11.0),
            FontId::proportional(11.0),
            text_color,
        );
        if rect.height() >= 30.0 && rect.width() >= 54.0 {
            let size = tessera::format::compact_size(node.size);
            painter.text(
                rect.left_bottom() + egui::vec2(3.0, -3.0),
                Align2::LEFT_BOTTOM,
                size,
                FontId::proportional(9.5),
                dim(text_color, 210),
            );
        }
    }
}

fn tag_mask(input: &Input<'_>, id: NodeId) -> u16 {
    input.tag_hits.get(id as usize).copied().unwrap_or(0)
}

fn tag_color(palette: &Palette, tags: &TagSet, index: usize) -> Color32 {
    match tags.tag(index) {
        Some(tag) => packed(tag.color),
        None => palette.dim,
    }
}

/// Bottom strip split into one segment per tag present in the subtree.
fn tag_strip(painter: &egui::Painter, palette: &Palette, input: &Input<'_>, rect: Rect, mask: u16) {
    let count = mask.count_ones() as usize;
    if count == 0 {
        return;
    }
    let inner = Rect::from_min_max(
        egui::pos2(rect.left() + 1.0, rect.bottom() - 4.0),
        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
    );
    if inner.width() < 2.0 || inner.height() < 1.0 {
        return;
    }
    let segment = inner.width() / count as f32;
    let mut drawn = 0usize;
    for bit in 0..16 {
        if mask & (1 << bit) == 0 {
            continue;
        }
        let left = inner.left() + segment * drawn as f32;
        let right = if drawn + 1 == count {
            inner.right()
        } else {
            left + segment
        };
        let seg = Rect::from_min_max(
            egui::pos2(left, inner.top()),
            egui::pos2(right, inner.bottom()),
        );
        painter.rect_filled(seg, 0.0, tag_color(palette, input.tags, bit));
        drawn += 1;
    }
}

fn dim(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// Unpack a `0xRRGGBB` tag color.
pub fn packed(color: u32) -> Color32 {
    Color32::from_rgb(
        ((color >> 16) & 0xff) as u8,
        ((color >> 8) & 0xff) as u8,
        (color & 0xff) as u8,
    )
}

/// Thin border used by the app to outline hovered/selected tiles.
pub fn outline(painter: &egui::Painter, rect: Rect, color: Color32, width: f32) {
    painter.rect_stroke(rect, 1.0, Stroke::new(width, color), StrokeKind::Inside);
}

/// Area left for a directory's descendants after its header strip.
pub(super) fn dir_content(rect: Rect) -> Rect {
    let header_height = if rect.height() >= 24.0 && rect.width() >= 34.0 {
        15.0
    } else {
        0.0
    };
    Rect::from_min_max(
        rect.min + egui::vec2(1.0, header_height + 1.0),
        rect.max - egui::vec2(1.0, 1.0),
    )
}
