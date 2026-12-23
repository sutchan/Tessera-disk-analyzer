//! The `App` struct: its public types and all state fields.

use std::path::PathBuf;
use std::time::Instant;

use tessera::i18n::Lang;
use tessera::model::{NodeId, Tree};
use tessera::scanner::{Progress, Scanner};
use tessera::tags::TagSet;

use crate::ui::dialogs::{ExportDialog, Picker, TagDialog};
use crate::ui::theme::{Palette, ThemeMode};

use super::frame_cache::FrameCache;
#[cfg(feature = "screenshot")]
use super::state::ShotState;
use super::state::{DiskInfo, View, ViewLayout};
use super::Settings;

mod new;
mod views;

/// Colour/icon semantics of a transient status-bar message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Success,
    Error,
}

/// One transient message in the status bar. `at` drives the fade and the
/// cleanup sweep, so the text itself never needs a timestamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusMessage {
    pub kind: StatusKind,
    pub text: String,
    pub at: Instant,
}

/// Persistent "this tree is a finished scan" badge.
///
/// Unlike [`StatusMessage`] it never fades with age and is never removed by the
/// status sweep: it stays on screen until the tree it describes is replaced
/// (a new scan starts, a cached scan is opened, a snapshot is restored).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionBadge {
    /// Elapsed scan time in milliseconds — the only figure the badge shows.
    pub elapsed_ms: u64,
    /// Figures used for the hover detail line.
    pub size: u64,
    pub files: u64,
    /// Scanned root, already shortened for display.
    pub root: String,
    pub at: Instant,
}

/// 轻量内容指纹：`(节点数, 总字节, root 直接子项数)`，三项都是 O(1) 读取。
///
/// 用于判断一次换树（尤其是 260 ms 的浅层预览刷新）是否真的改动了内容：
/// 扫描 worker 只追加节点、root 恒定，因此内容没变时三项都不变。
/// 注意指纹不含路径与名称——换 root 由调用方另行判定，名称变化不影响布局
/// 与 `top_files`（后者存的是 NodeId，名称在绘制时按当前树读取）。
pub(crate) type ContentFingerprint = (usize, u64, usize);

/// 读取树的轻量内容指纹，O(1)：`nodes.len()` / `total_size()`（取 root 的 size）
/// / `children(root).len()`。
pub(crate) fn content_fingerprint(tree: &Tree) -> ContentFingerprint {
    (
        tree.nodes.len(),
        tree.total_size(),
        tree.children(tree.root).len(),
    )
}

pub struct App {
    pub settings: Settings,
    pub lang: Lang,
    pub settings_open: bool,
    /// 0 general, 1 scanning, 2 interface, 3 about.
    pub settings_tab: u8,
    pub volume_menu_open: bool,
    /// 窄窗（窗口宽度 < 700 pt）下侧栏是否以覆盖式抽屉唤出。
    ///
    /// 纯运行时状态：用户的 `settings.show_sidebar` 持久化设置不受影响，
    /// 窗口拉宽后自动清零并回到常驻面板。
    pub sidebar_drawer_open: bool,
    /// 窄窗下详情面板是否以覆盖式抽屉唤出（同 [`Self::sidebar_drawer_open`]）。
    pub details_drawer_open: bool,
    pub theme: ThemeMode,
    pub palette: Palette,
    pub(crate) applied_theme: Option<ThemeMode>,
    /// OS / `TESSERA_REDUCE_MOTION` reduced-motion preference (WCAG 2.3.3).
    /// When true, scan progress uses static visuals and egui animations are off.
    pub reduced_motion: bool,

    pub path_input: String,
    /// The installed tree. Shared through an `Arc` so the background snapshot
    /// writer can hold it without deep-copying a multi-hundred-thousand-node
    /// tree on the UI thread.
    pub tree: Option<std::sync::Arc<Tree>>,
    /// The tree currently shown is a shallow preview from a running scanner.
    pub tree_is_preview: bool,
    pub last_preview: Instant,
    /// 帧/预览世代：每次换树（含每 260 ms 的浅层预览刷新）都递增，只作为
    /// 交互与重绘节奏的世代号，不再驱动 treemap 布局等昂贵派生数据。
    pub generation: u64,
    /// 内容版本：仅当树的内容指纹（见 [`content_fingerprint`]）变化、或换入
    /// 完整树/换了 root 时才递增。`panes/pane.rs` 的 `LayoutKey` 用它做失效键，
    /// 因此连续两次内容相同的预览不会重跑布局。
    pub content_version: u64,
    /// 上次安装的树的内容指纹；`None` 表示尚未安装任何树。
    pub(crate) content_fingerprint: Option<ContentFingerprint>,
    /// Tree content version (keys expensive whole-tree derived caches).
    pub tree_version: u64,

    pub views: Vec<View>,
    pub active: usize,
    pub layout: ViewLayout,

    pub scanner: Option<Scanner>,
    pub progress: Progress,
    pub pending_scan: Option<PathBuf>,

    pub tags: TagSet,
    pub tag_hits: Vec<u16>,
    /// Preview refreshes only mark the hit mask stale; the O(N×T) recompute is
    /// throttled to one per [`super::tag_actions::TAG_DEBOUNCE`] window.
    pub(crate) tag_dirty: bool,
    pub(crate) last_tag_recompute: Instant,
    pub tag_dialog: Option<TagDialog>,

    pub top_files: Vec<NodeId>,
    /// Derived per-frame data, invalidated by `tree_version` when a tree is swapped in.
    pub(crate) frame_cache: FrameCache,

    /// Finished scans kept in memory so switching back is instant. Shared with
    /// `tree` through `Arc`, so caching a scan never copies it.
    pub cache: Vec<(PathBuf, std::sync::Arc<Tree>)>,
    /// Whether the on-disk snapshot from a previous session exists.
    pub snapshot_available: bool,
    /// Background snapshot writer; polled each frame so disk I/O never blocks UI.
    pub(crate) pending_snapshot: Option<std::thread::JoinHandle<std::io::Result<u64>>>,

    pub disks: Vec<DiskInfo>,
    /// Explicit volume candidate chosen by a single click. `None` falls back to
    /// the derived `current_volume_index()`; `Some` wins over it for display
    /// and for "scan selected" actions. Scanning never changes what a click
    /// selects on its own.
    pub selected_volume: Option<usize>,
    pub picker_open: bool,
    pub picker: Picker,
    pub export: Option<ExportDialog>,
    pub help_open: bool,
    /// Transient message, swept after [`super::status::STATUS_TTL`].
    pub status: Option<StatusMessage>,
    /// Persistent completion badge, never swept.
    pub completion: Option<CompletionBadge>,
    pub frames: u64,

    #[cfg(feature = "screenshot")]
    pub(crate) shot: Option<ShotState>,
}
