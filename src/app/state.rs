use std::path::PathBuf;

use tessera::filter::Filter;
use tessera::model::NodeId;

use crate::ui::treemap_view::DrawnTile;

#[derive(Clone)]
pub struct DiskInfo {
    pub label: String,
    pub mount: PathBuf,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
    pub kind: String,
}

impl DiskInfo {
    pub fn list() -> Vec<Self> {
        let mut out = Vec::new();
        if let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() {
            for disk in &disks {
                let total = disk.total_space();
                if total == 0 {
                    continue;
                }
                let mount = disk.mount_point().to_path_buf();
                let name = disk.name().to_string_lossy().trim().to_string();
                out.push(Self {
                    label: if name.is_empty() {
                        mount.display().to_string()
                    } else {
                        name
                    },
                    mount,
                    total,
                    free: disk.available_space(),
                    removable: disk.is_removable(),
                    kind: format!("{:?}", disk.kind()),
                });
            }
        }
        out.sort_by(|a, b| a.mount.cmp(&b.mount));
        out.dedup_by(|a, b| a.mount == b.mount);
        out
    }

    /// Mount point without a trailing separator, e.g. `C:` or `/home`.
    pub fn mount_label(&self) -> String {
        let text = self.mount.display().to_string();
        let trimmed = text.trim_end_matches(['\\', '/']);
        if trimmed.is_empty() {
            "/".to_string()
        } else {
            trimmed.to_string()
        }
    }

    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }

    pub fn used_fraction(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.used() as f64 / self.total as f64) as f32
        }
    }
}

/// How many treemap views share the scan at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewLayout {
    One,
    Two,
    Quad,
}

impl ViewLayout {
    pub const ALL: [ViewLayout; 3] = [ViewLayout::One, ViewLayout::Two, ViewLayout::Quad];

    pub fn count(self) -> usize {
        match self {
            ViewLayout::One => 1,
            ViewLayout::Two => 2,
            ViewLayout::Quad => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ViewLayout::One => "1",
            ViewLayout::Two => "2",
            ViewLayout::Quad => "4",
        }
    }

    pub fn description(self, lang: tessera::i18n::Lang) -> &'static str {
        match self {
            ViewLayout::One => lang.t("Single view", "单视图"),
            ViewLayout::Two => lang.t("Two views side by side", "双视图并排"),
            ViewLayout::Quad => lang.t("Four views in a grid", "四视图网格"),
        }
    }

    pub fn from_count(count: usize) -> Self {
        match count {
            0 | 1 => ViewLayout::One,
            2 | 3 => ViewLayout::Two,
            _ => ViewLayout::Quad,
        }
    }
}

/// One treemap pane: its own zoom position, filter and selection, sharing the
/// single scanned tree.
pub struct View {
    pub focus: NodeId,
    pub selected: Option<NodeId>,
    pub history: Vec<NodeId>,
    pub filter_text: String,
    pub filter: Filter,
    /// Localized syntax messages for unrecognized filter tokens, shown inline
    /// under the filter box.
    pub filter_errors: Vec<String>,
    pub filtered: Vec<u64>,
    pub(crate) filter_key: Option<(u64, String)>,
    pub tiles: Vec<DrawnTile>,
    pub layout_key: Option<LayoutKey>,
    pub layout_stats: crate::ui::treemap_view::LayoutStats,
    pub hovered: Option<NodeId>,
    pub depth_limit: u8,
}

/// Everything that makes tile rectangles stale. Hover, selection and colours
/// deliberately do not appear here: they are painted on top of cached tiles.
///
/// `content_version` 是树的内容版本（`App::content_version`），只在内容指纹变化
/// 或换入完整树时递增；预览刷新的帧世代（`App::generation`）刻意不放进来，
/// 这样内容相同的连续预览不会重跑 treemap 布局。
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutKey {
    pub content_version: u64,
    pub focus: NodeId,
    pub depth_limit: u8,
    pub area: (i32, i32, i32, i32),
    pub filter: String,
}

impl View {
    #[cfg(test)]
    pub fn new(focus: NodeId) -> Self {
        Self::new_with_depth(focus, 4)
    }

    /// Create a view with an explicit starting depth, used for new scans so
    /// the default zoom depth from settings takes effect immediately.
    pub fn new_with_depth(focus: NodeId, depth_limit: u8) -> Self {
        Self {
            focus,
            selected: None,
            history: Vec::new(),
            filter_text: String::new(),
            filter: Filter::default(),
            filter_errors: Vec::new(),
            filtered: Vec::new(),
            filter_key: None,
            tiles: Vec::new(),
            layout_key: None,
            layout_stats: crate::ui::treemap_view::LayoutStats::default(),
            hovered: None,
            depth_limit: depth_limit.clamp(1, 9),
        }
    }

    pub fn filter_active(&self) -> bool {
        !self.filter.is_empty()
    }
}

#[cfg(feature = "screenshot")]
pub(crate) struct ShotState {
    pub(crate) path: PathBuf,
    pub(crate) requested: bool,
    pub(crate) done: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
