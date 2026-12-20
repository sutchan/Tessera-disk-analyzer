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

pub struct App {
    pub settings: Settings,
    pub lang: Lang,
    pub settings_open: bool,
    /// 0 general, 1 scanning, 2 interface, 3 about.
    pub settings_tab: u8,
    pub volume_menu_open: bool,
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
    /// Preview refresh version (drives cheap, bounded layout).
    pub generation: u64,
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
    pub tag_dialog: Option<TagDialog>,

    pub top_files: Vec<NodeId>,
    /// Derived per-frame data, invalidated by `generation` when a tree is swapped in.
    pub(crate) frame_cache: FrameCache,

    /// Finished scans kept in memory so switching back is instant. Shared with
    /// `tree` through `Arc`, so caching a scan never copies it.
    pub cache: Vec<(PathBuf, std::sync::Arc<Tree>)>,
    /// Whether the on-disk snapshot from a previous session exists.
    pub snapshot_available: bool,
    /// Background snapshot writer; polled each frame so disk I/O never blocks UI.
    pub(crate) pending_snapshot: Option<std::thread::JoinHandle<std::io::Result<u64>>>,

    pub disks: Vec<DiskInfo>,
    pub picker_open: bool,
    pub picker: Picker,
    pub export: Option<ExportDialog>,
    pub help_open: bool,
    pub status: Option<(String, Instant)>,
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
            theme,
            palette,
            applied_theme: None,
            path_input: start_dir.display().to_string(),
            tree: None,
            tree_is_preview: false,
            last_preview: Instant::now(),
            generation: 0,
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
            tag_dialog: None,
            top_files: Vec::new(),
            frame_cache: FrameCache::default(),
            cache: Vec::new(),
            snapshot_available: tessera::cache::default_path().exists(),
            pending_snapshot: None,
            disks: DiskInfo::list(),
            picker_open: false,
            picker: Picker::new(&start_dir, lang),
            export: None,
            help_open: false,
            status: super::status::missing_path_status(lang, &start_path),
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
                app.status = Some((message, Instant::now()));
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
}
