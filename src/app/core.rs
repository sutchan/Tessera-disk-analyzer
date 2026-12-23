use std::path::PathBuf;
use std::time::Instant;

use tessera::i18n::Lang;
use tessera::model::{NodeId, Tree};
use tessera::scanner::{Progress, Scanner};
use tessera::tags::{self, TagSet};

use crate::fonts;
use crate::ui::dialogs::{ExportDialog, Picker, TagDialog};
use crate::ui::theme::{Palette, ThemeMode};

use super::frame_cache::FrameCache;
use super::home_dir;
#[cfg(feature = "screenshot")]
use super::state::ShotState;
use super::state::{DiskInfo, View, ViewLayout};
use super::Settings;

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

impl App {
    pub(crate) fn new(
        cc: &eframe::CreationContext<'_>,
        start_path: Option<PathBuf>,
        shot_path: Option<PathBuf>,
        view_count: usize,
    ) -> Self {
        fonts::install(&cc.egui_ctx);
        #[cfg(not(feature = "screenshot"))]
        let _ = &shot_path;

        let settings = Settings::load();
        let theme = settings.theme;
        let lang = settings.lang;
        let default_depth = settings.default_depth;
        let palette = Palette::new(theme);
        let layout = ViewLayout::from_count(view_count);
        let start_dir = start_path
            .clone()
            .filter(|path| path.exists())
            .unwrap_or_else(home_dir);

        let mut app = Self {
            settings,
            lang,
            settings_open: false,
            settings_tab: 0,
            volume_menu_open: false,
            sidebar_drawer_open: false,
            details_drawer_open: false,
            theme,
            palette,
            applied_theme: None,
            path_input: start_dir.display().to_string(),
            tree: None,
            tree_is_preview: false,
            last_preview: Instant::now(),
            generation: 0,
            content_version: 0,
            content_fingerprint: None,
            tree_version: 0,
            views: (0..layout.count())
                .map(|_| View::new_with_depth(0, default_depth))
                .collect(),
            active: 0,
            layout,
            scanner: None,
            progress: Progress::default(),
            pending_scan: start_path.clone().filter(|path| path.exists()),
            tags: TagSet::load_or_default(&tags::config_path()),
            tag_hits: Vec::new(),
            tag_dirty: false,
            // Start one debounce window in the past so the first live preview
            // paints its tags immediately instead of waiting 500 ms.
            last_tag_recompute: Instant::now() - super::tag_actions::TAG_DEBOUNCE,
            tag_dialog: None,
            top_files: Vec::new(),
            frame_cache: FrameCache::default(),
            cache: Vec::new(),
            snapshot_available: tessera::cache::default_path().exists(),
            pending_snapshot: None,
            disks: DiskInfo::list(),
            selected_volume: None,
            picker_open: false,
            picker: Picker::new(&start_dir, lang),
            export: None,
            help_open: false,
            status: super::status::missing_path_status(lang, &start_path),
            completion: None,
            frames: 0,
            #[cfg(feature = "screenshot")]
            shot: shot_path.map(|path| ShotState {
                path,
                requested: false,
                done: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            }),
        };

        if let Some(path) = start_path {
            app.path_input = path.display().to_string();
        }
        if app.tags.is_empty() {
            // Persist the starter tags once so the file can be edited by hand.
            if let Err(err) = app.tags.save(&tags::config_path()) {
                let message = match app.lang {
                    Lang::En => format!("Could not save starter tags: {err}"),
                    Lang::ZhCn => format!("无法保存默认标签：{err}"),
                };
                app.set_error(message);
            }
        }
        if app.settings.restore_last && app.pending_scan.is_none() && app.snapshot_available {
            app.restore_snapshot();
        }
        app
    }

    // ----- views --------------------------------------------------------

    pub fn view(&self) -> &View {
        &self.views[self.active]
    }

    pub fn set_layout(&mut self, layout: ViewLayout) {
        if self.layout == layout {
            return;
        }
        self.layout = layout;
        let focus = self.tree.as_ref().map(|tree| tree.root).unwrap_or(0);
        let depth = self.settings.default_depth;
        while self.views.len() < layout.count() {
            self.views.push(View::new_with_depth(focus, depth));
        }
        if self.active >= layout.count() {
            self.active = 0;
        }
    }

    pub fn set_view(&mut self, index: usize) -> bool {
        if index < self.views.len() && index < self.layout.count() && self.active != index {
            self.active = index;
            return true;
        }
        false
    }

    // ----- narrow-window drawers ----------------------------------------

    /// 窄窗抽屉的运行时归一化，`App::ui` 每帧调用一次：
    /// - 窗口够宽（`narrow == false`）：清零抽屉开关，回到常驻面板；
    /// - 窄窗：用户设置里本就隐藏的面板，其抽屉开关一并清零（否则重新显示
    ///   设置时抽屉会凭空弹出）。
    ///
    /// 全程只动运行时字段，不写 `settings.show_sidebar` / `show_details`：
    /// 用户的持久化面板设置在窄窗里也保持原样。
    pub(crate) fn normalize_drawers(&mut self, narrow: bool) {
        if narrow {
            self.sidebar_drawer_open &= self.settings.show_sidebar;
            self.details_drawer_open &= self.settings.show_details;
        } else {
            self.sidebar_drawer_open = false;
            self.details_drawer_open = false;
        }
    }

    /// 是否有抽屉正开着（仅窄窗下可能为真）。
    pub(crate) fn drawer_open(&self) -> bool {
        self.sidebar_drawer_open || self.details_drawer_open
    }

    /// 收起所有抽屉（Esc / 标题栏 `×` / 点击背板）。
    pub(crate) fn close_drawers(&mut self) {
        self.sidebar_drawer_open = false;
        self.details_drawer_open = false;
    }
}
