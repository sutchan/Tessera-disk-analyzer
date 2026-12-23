//! 派生数据的帧缓存：以树内容版本为失效键，避免逐帧重复遍历整棵树。
//!
//! 调用方传入的是 `App::tree_version`：换入完整树、或预览内容指纹变化时
//! 递增，缓存自然失效；内容相同的连续预览刷新不会重跑整树遍历。
//! 颜色不缓存：标签编辑会即时改写 `tag_hits`，颜色由调用方按当前标签与主题叠加。

use tessera::model::{Category, NodeId, Tree};

use super::state::View;

/// 子节点行的结构部分。权重已按过滤口径计算，名称只在缓存未命中时克隆。
#[derive(Clone)]
pub(crate) struct ChildRow {
    pub(crate) id: NodeId,
    pub(crate) name: String,
    pub(crate) weight: u64,
    pub(crate) is_dir: bool,
    pub(crate) category: Category,
}

struct ChildCache {
    key: (u64, NodeId, String),
    rows: Vec<ChildRow>,
    total: usize,
}

/// 侧栏统计与详情栏列表的缓存。
#[derive(Default)]
pub(crate) struct FrameCache {
    totals: Option<(u64, [u64; 9])>,
    children: Option<ChildCache>,
}

impl FrameCache {
    /// 全树文件类型字节统计。只在 generation 变化时遍历一次。
    pub(crate) fn category_totals(&mut self, tree: &Tree, generation: u64) -> [u64; 9] {
        if let Some((cached_generation, totals)) = self.totals {
            if cached_generation == generation {
                return totals;
            }
        }
        let totals = tree.category_totals();
        self.totals = Some((generation, totals));
        totals
    }

    /// 焦点节点的子节点列表（权重降序，最多 200 条）及过滤后的原始总数。
    pub(crate) fn children(
        &mut self,
        tree: &Tree,
        view: &View,
        generation: u64,
    ) -> (&[ChildRow], usize) {
        if !tree.contains(view.focus) {
            return (&[], 0);
        }
        // 命中路径不克隆 filter_text：每帧省一次 String 分配。
        let cached = self.children.as_ref().is_some_and(|cache| {
            cache.key.0 == generation
                && cache.key.1 == view.focus
                && cache.key.2 == view.filter_text
        });
        if !cached {
            // 缓存只放结构和权重；颜色留给调用方逐帧叠加，标签编辑才能即时生效。
            let filtered = &view.filtered;
            let filter_active = view.filter_active();
            let mut rows: Vec<ChildRow> = tree
                .children(view.focus)
                .iter()
                .filter_map(|id| {
                    let child = tree.node(*id);
                    let weight = if filter_active {
                        filtered.get(*id as usize).copied().unwrap_or(0)
                    } else {
                        child.size
                    };
                    // A filter hides non-matching entries, including zero-weight
                    // ones. Without a filter, empty folders and zero-byte files
                    // are real contents and must remain visible in the details
                    // list; the treemap separately skips zero-area tiles.
                    if filter_active && weight == 0 {
                        return None;
                    }
                    Some(ChildRow {
                        id: *id,
                        name: child.name.clone(),
                        weight,
                        is_dir: child.is_dir(),
                        category: child.category,
                    })
                })
                .collect();
            rows.sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| a.name.cmp(&b.name)));
            let total = rows.len();
            rows.truncate(200);
            let key = (generation, view.focus, view.filter_text.clone());
            self.children = Some(ChildCache { key, rows, total });
        }
        let cache = self.children.as_ref().expect("cache ensured above");
        (&cache.rows, cache.total)
    }
}

#[cfg(test)]
mod tests;
