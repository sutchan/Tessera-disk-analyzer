//! Construction of `App` from the `eframe` creation context.

use std::path::PathBuf;
use std::time::Instant;

use tessera::tags::{self, TagSet};

use crate::fonts;

use super::super::home_dir;
use super::super::state::{DiskInfo, View, ViewLayout};
use super::super::status;
use super::super::tag_actions::TAG_DEBOUNCE;
use super::super::Settings;
use super::App;

impl App {
    pub(crate) fn new(
        cc: &eframe::CreationContext<'_>,
        start_path: Option<PathBuf>,
        shot_path: Option<PathBuf>,
        view_count: usize,
    ) -> Self {
        fonts::install(&cc.egui_ctx);
        let reduced_motion = crate::ui::motion::prefers_reduced_motion();
        if reduced_motion {
            crate::ui::motion::disable_egui_animations(&cc.egui_ctx);
        }
        #[cfg(not(feature = "screenshot"))]
        let _ = &shot_path;

        let settings = Settings::load();
        let theme = settings.theme;
        let lang = settings.lang;
        let default_depth = settings.default_depth;
        let palette = crate::ui::theme::Palette::new(theme);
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
            reduced_motion,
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
            progress: tessera::scanner::Progress::default(),
            pending_scan: start_path.clone().filter(|path| path.exists()),
            tags: TagSet::load_or_default(&tags::config_path()),
            tag_hits: Vec::new(),
            tag_dirty: false,
            // Start one debounce window in the past so the first live preview
            // paints its tags immediately instead of waiting 500 ms.
            last_tag_recompute: Instant::now() - TAG_DEBOUNCE,
            tag_dialog: None,
            top_files: Vec::new(),
            frame_cache: Default::default(),
            cache: Vec::new(),
            snapshot_available: tessera::cache::default_path().exists(),
            pending_snapshot: None,
            disks: DiskInfo::list(),
            selected_volume: None,
            picker_open: false,
            picker: crate::ui::dialogs::Picker::new(&start_dir, lang),
            export: None,
            help_open: false,
            status: status::missing_path_status(lang, &start_path),
            completion: None,
            frames: 0,
            #[cfg(feature = "screenshot")]
            shot: shot_path.map(|path| super::super::state::ShotState {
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
                    tessera::i18n::Lang::En => format!("Could not save starter tags: {err}"),
                    tessera::i18n::Lang::ZhCn => format!("无法保存默认标签：{err}"),
                };
                app.set_error(message);
            }
        }
        if app.settings.restore_last && app.pending_scan.is_none() && app.snapshot_available {
            app.restore_snapshot();
        }
        app
    }
}
