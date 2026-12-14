use eframe::egui::{self, Color32, FontId, Rect, Stroke, StrokeKind};

use tessera::format::{human_count, human_size, percent};
use tessera::model::{NodeId, Tree};

use crate::app::View;
use crate::ui::text::{fit, shorten};
use crate::ui::theme::Palette;
use tessera::tags::TagSet;

pub(super) fn relative_path(tree: &Tree, focus: NodeId) -> String {
    if focus == tree.root {
        return shorten(&tree.root_path.display().to_string(), 48);
    }
    let mut names: Vec<&str> = Vec::new();
    let mut cur = focus;
    loop {
        if cur == tree.root {
            break;
        }
        let node = tree.node(cur);
        names.push(node.name.as_str());
        match node.parent {
            Some(parent) => cur = parent,
            None => break,
        }
    }
    let tail: Vec<&str> = names.iter().rev().take(4).copied().collect();
    format!("… › {}", tail.join(" › "))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tooltip(
    painter: &egui::Painter,
    area: Rect,
    palette: &Palette,
    tree: &Tree,
    tags: &TagSet,
    tag_hits: &[u16],
    view: &View,
    id: NodeId,
    pointer: egui::Pos2,
    focus_size: u64,
    lang: tessera::i18n::Lang,
) {
    let node = tree.node(id);
    let path = tree.path_string(id);
    let mut lines = vec![fit(&path, 440.0, 11.0)];
    if node.is_dir() {
        let stats = match lang {
            tessera::i18n::Lang::En => format!(
                "{}  ·  {} of view  ·  {} files in {} folders",
                human_size(node.size),
                percent(node.size, focus_size),
                human_count(node.files),
                human_count(node.dirs)
            ),
            tessera::i18n::Lang::ZhCn => format!(
                "{}  ·  占视图 {}  ·  {} 个文件，{} 个文件夹",
                human_size(node.size),
                percent(node.size, focus_size),
                human_count(node.files),
                human_count(node.dirs)
            ),
        };
        lines.push(stats);
        lines.push(lang.t("Double-click to zoom in", "双击放大").to_string());
    } else {
        let stats = match lang {
            tessera::i18n::Lang::En => format!(
                "{}  ·  {} of view  ·  {}",
                human_size(node.size),
                percent(node.size, focus_size),
                node.category.label()
            ),
            tessera::i18n::Lang::ZhCn => format!(
                "{}  ·  占视图 {}  ·  {}",
                human_size(node.size),
                percent(node.size, focus_size),
                node.category.label_for(lang)
            ),
        };
        lines.push(stats);
    }
    let mask = tag_hits.get(id as usize).copied().unwrap_or(0);
    for (index, tag) in tags.tags().iter().enumerate() {
        if mask & (1 << index) != 0 {
            lines.push(format!("{} {}", lang.t("Tag:", "标签："), tag.label));
        }
    }
    if view.filter_active() {
        let kept = view.filtered.get(id as usize).copied().unwrap_or(0);
        if kept != node.size {
            lines.push(format!(
                "{} {}",
                lang.t("Filter keeps", "过滤后保留"),
                human_size(kept)
            ));
        }
    }

    let galley = painter.layout(
        lines.join("\n"),
        FontId::proportional(11.0),
        palette.text,
        440.0,
    );
    let size = galley.size() + egui::vec2(16.0, 12.0);
    let mut position = pointer + egui::vec2(14.0, 16.0);
    if position.x + size.x > area.right() {
        position.x = (pointer.x - size.x - 14.0).max(area.left() + 4.0);
    }
    if position.y + size.y > area.bottom() {
        position.y = (area.bottom() - size.y - 6.0).max(area.top() + 4.0);
    }
    let rect = Rect::from_min_size(position, size);
    painter.rect_filled(
        rect.translate(egui::vec2(2.0, 3.0)),
        6.0,
        Color32::from_black_alpha(0x90),
    );
    painter.rect_filled(rect, 6.0, palette.panel);
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + egui::vec2(8.0, 6.0), galley, palette.text);
}
