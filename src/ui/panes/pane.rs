use eframe::egui::{self, Align2, FontId, Rect, Sense, Stroke};

use tessera::format::human_size;
use tessera::model::NodeId;

use crate::app::{App, LayoutKey};
use crate::ui::treemap_view::{self, Input};

use super::header::draw_header;
use super::path::tooltip;
use super::HEADER;

pub(crate) fn pane(app: &mut App, ui: &mut egui::Ui, rect: Rect, index: usize) {
    ui.push_id(("treemap-view-pane", index), |ui| {
        pane_inner(app, ui, rect, index)
    });
}

fn pane_inner(app: &mut App, ui: &mut egui::Ui, rect: Rect, index: usize) {
    if rect.width() < 40.0 || rect.height() < 40.0 {
        return;
    }
    let palette = app.palette;
    let lang = app.lang;
    let response = ui.allocate_rect(rect, Sense::click());
    if response.clicked() {
        app.set_view(index);
    }
    let active = app.active == index;

    let painter = ui.painter().clone();
    painter.rect_filled(rect, 3.0, palette.canvas);

    let header = Rect::from_min_size(rect.min, egui::vec2(rect.width(), HEADER));
    let content = Rect::from_min_max(
        egui::pos2(rect.left() + 1.0, header.bottom() + 1.0),
        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
    );

    // `draw_center` 保证有树才调用本函数，但跨模块的不变量不该靠 expect 兜底。
    let Some(tree) = app.tree.as_ref() else {
        return;
    };
    let tags = &app.tags;
    let tag_hits = &app.tag_hits;
    // 布局键用「内容版本」而不是「帧/预览世代 `generation`」：预览每 260 ms
    // 刷新一次，但内容指纹没变时 `content_version` 不变，布局可直接复用。
    let content_version = app.content_version;
    let view = &mut app.views[index];
    if !tree.contains(view.focus) {
        view.focus = tree.root;
        view.selected = None;
        view.hovered = None;
        view.history.clear();
    }

    draw_header(&painter, &palette, header, active, index, tree, view, lang);
    painter.line_segment(
        [
            egui::pos2(header.left(), header.bottom()),
            egui::pos2(header.right(), header.bottom()),
        ],
        Stroke::new(1.0, palette.border),
    );

    if tree.node(view.focus).is_dir() && tree.children(view.focus).is_empty() {
        painter.text(
            content.center(),
            Align2::CENTER_CENTER,
            lang.t("Nothing here", "这里没有内容"),
            FontId::proportional(11.0),
            palette.dim,
        );
    } else {
        let input = Input {
            tree,
            filtered: &view.filtered,
            filter_active: view.filter_active(),
            focus: view.focus,
            depth_limit: view.depth_limit,
            tags,
            tag_hits,
        };
        let layout_key = LayoutKey {
            content_version,
            focus: view.focus,
            depth_limit: view.depth_limit,
            area: (
                content.min.x as i32,
                content.min.y as i32,
                content.width() as i32,
                content.height() as i32,
            ),
            filter: view.filter_text.clone(),
        };
        if view.layout_key.as_ref() != Some(&layout_key) {
            view.layout_stats = treemap_view::layout(content, &input, &mut view.tiles);
            view.layout_key = Some(layout_key);
        }
        treemap_view::paint(&painter, &palette, &input, &view.tiles);
        if view.layout_stats.drawn == 0 && view.filter_active() {
            painter.text(
                content.center(),
                Align2::CENTER_CENTER,
                lang.t("No matches — clear the filter", "没有匹配项 — 试试清空过滤"),
                FontId::proportional(11.0),
                palette.dim,
            );
        }
        if view.layout_stats.omitted_nodes > 0 {
            painter.text(
                content.right_bottom() + egui::vec2(-6.0, -4.0),
                Align2::RIGHT_BOTTOM,
                format!(
                    "{} {} ({})",
                    view.layout_stats.omitted_nodes,
                    lang.t("items not drawn", "项未绘制"),
                    human_size(view.layout_stats.omitted_bytes)
                ),
                FontId::proportional(9.5),
                palette.error,
            );
        }
    }

    let pointer = ui
        .input(|input| input.pointer.hover_pos())
        .filter(|pos| content.contains(*pos));
    view.hovered = pointer.and_then(|pos| {
        view.tiles
            .iter()
            .rev()
            .find(|tile| tile.rect.contains(pos))
            .map(|tile| tile.id)
    });

    let mut new_focus: Option<NodeId> = None;
    let mut new_selection: Option<Option<NodeId>> = None;

    if let Some(id) = view.hovered {
        if let Some(tile) = view.tiles.iter().rev().find(|tile| tile.id == id).copied() {
            painter.rect_filled(tile.rect, 1.0, palette.hover_fill);
            treemap_view::outline(&painter, tile.rect, palette.hover_stroke, 1.5);
        }
        if tree.node(id).is_dir() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if let Some(id) = view.selected {
        if let Some(tile) = view.tiles.iter().rev().find(|tile| tile.id == id).copied() {
            treemap_view::outline(&painter, tile.rect, palette.selected, 2.0);
        }
    }

    let enter = response.double_clicked()
        && view
            .hovered
            .map(|id| tree.node(id).is_dir() && id != view.focus)
            .unwrap_or(false);
    if enter {
        new_focus = view.hovered;
    } else if response.clicked() {
        new_selection = Some(view.hovered);
    }

    if let (Some(id), Some(pos), Some(focus_size)) =
        (view.hovered, pointer, Some(tree.node(view.focus).size))
    {
        tooltip(
            &painter, content, &palette, tree, tags, tag_hits, view, id, pos, focus_size, lang,
        );
    }

    treemap_view::outline(
        &painter,
        rect,
        if active {
            palette.accent
        } else {
            palette.border
        },
        if active { 1.5 } else { 1.0 },
    );

    if let Some(id) = new_focus {
        app.focus_node(id);
    } else if let Some(selection) = new_selection {
        app.views[index].selected = selection;
    }
}
