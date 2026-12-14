//! 详情栏数据构建。列表按 `(generation, focus, filter_text)` 缓存，颜色逐帧叠加，
//! 这样标签编辑与主题切换仍然即时生效，而不必重复排序整个目录。

use eframe::egui::Color32;

use crate::app::App;
use crate::ui::treemap_view::packed;
use tessera::model::NodeId;

use super::DetailsData;

pub(super) fn build(app: &mut App) -> Option<DetailsData> {
    let tree = app.tree.as_ref()?;
    let palette = app.palette;
    let active = app.active;
    let focus = app.views.get(active)?.focus;
    if !tree.contains(focus) {
        return None;
    }
    let selected = app.views[active].selected;
    let filter_active = app.views[active].filter_active();
    let focus_tags = app.tag_hits.get(focus as usize).copied().unwrap_or(0);
    let tag_list: Vec<(String, u32)> = app
        .tags
        .tags()
        .iter()
        .map(|tag| (tag.label.clone(), tag.color))
        .collect();

    let filtered = &app.views[active].filtered;
    let focus_size = if filter_active {
        filtered.get(focus as usize).copied().unwrap_or(0)
    } else {
        tree.node(focus).size
    };
    let node = tree.node(focus);
    let (rows, child_total) = app
        .frame_cache
        .children(tree, &app.views[active], app.tree_version);
    let children: Vec<(NodeId, String, u64, Color32, bool)> = rows
        .iter()
        .map(|row| {
            let mask = app.tag_hits.get(row.id as usize).copied().unwrap_or(0);
            let color = if mask != 0 {
                let index = mask.trailing_zeros() as usize;
                packed(tag_list.get(index).map(|t| t.1).unwrap_or(0))
            } else if row.is_dir {
                palette.dir_header
            } else {
                palette.category(row.category)
            };
            (row.id, row.name.clone(), row.weight, color, row.is_dir)
        })
        .collect();

    let top_files: Vec<(NodeId, String, u64, Color32)> = app
        .top_files
        .iter()
        .filter_map(|id| {
            if !tree.contains(*id) {
                return None;
            }
            let file = tree.node(*id);
            let weight = if filter_active {
                filtered.get(*id as usize).copied().unwrap_or(0)
            } else {
                file.size
            };
            if weight == 0 {
                return None;
            }
            let mask = app.tag_hits.get(*id as usize).copied().unwrap_or(0);
            let color = if mask != 0 {
                packed(tag_list.get(mask.trailing_zeros() as usize)?.1)
            } else {
                palette.category(file.category)
            };
            Some((*id, file.name.clone(), weight, color))
        })
        .collect();

    Some(DetailsData {
        lang: app.lang,
        palette,
        selected,
        focus_name: node.name.clone(),
        focus_path: tree.path_string(focus),
        focus_size,
        focus_files: node.files,
        focus_dirs: node.dirs,
        focus_streams: node.streams,
        focus_stream_bytes: node.stream_bytes,
        focus_tags,
        focus_is_dir: node.is_dir(),
        tag_list,
        children,
        child_total,
        top_files,
    })
}
