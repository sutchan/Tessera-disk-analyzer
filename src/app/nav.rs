use super::*;

use std::time::Instant;

use tessera::filter::{filtered_sizes, Filter};
use tessera::model::NodeId;

impl App {
    // ----- navigation ---------------------------------------------------

    pub fn focus_node(&mut self, id: NodeId) {
        let Some(tree) = &self.tree else { return };
        if (id as usize) >= tree.nodes.len() {
            return;
        }
        if id == self.view().focus {
            return;
        }
        let index = self.active;
        if index >= self.views.len() {
            return;
        }
        let view = &mut self.views[index];
        view.history.push(view.focus);
        view.focus = id;
        view.selected = None;
        view.hovered = None;
    }

    pub fn go_up(&mut self) {
        let Some(tree) = &self.tree else { return };
        let focus = self.view().focus;
        if (focus as usize) >= tree.nodes.len() {
            return;
        }
        if let Some(parent) = tree.node(focus).parent {
            self.focus_node(parent);
        }
    }

    pub fn go_back(&mut self) {
        let Some(tree) = &self.tree else { return };
        let index = self.active;
        if index >= self.views.len() {
            return;
        }
        let previous = self.views[index].history.pop();
        if let Some(previous) = previous {
            let focus = if (previous as usize) < tree.nodes.len() {
                previous
            } else {
                tree.root
            };
            let view = &mut self.views[index];
            view.focus = focus;
            view.selected = None;
            view.hovered = None;
        }
    }

    /// Moves the tree focus/selection to a node ("reveal in tree"). Distinct
    /// from [`App::file_manager`], which asks the OS shell to select/open it.
    pub fn reveal_in_tree(&mut self, id: NodeId) {
        let Some(tree) = &self.tree else { return };
        if (id as usize) >= tree.nodes.len() {
            return;
        }
        if !tree.node(id).is_dir() {
            if let Some(parent) = tree.node(id).parent {
                self.focus_node(parent);
                let index = self.active;
                if index < self.views.len() {
                    self.views[index].selected = Some(id);
                }
                return;
            }
        }
        self.focus_node(id);
    }

    /// Hands the node over to the platform file manager: either selects it or
    /// opens the containing folder.
    pub fn file_manager(&mut self, id: NodeId, action: FileManagerAction) {
        let Some(tree) = &self.tree else { return };
        if (id as usize) >= tree.nodes.len() {
            return;
        }
        let path = tree.path_of(id);
        let is_dir = tree.node(id).is_dir();
        let lang = self.lang;
        let outcome = match action {
            FileManagerAction::Select => tessera::shell::reveal(&path),
            FileManagerAction::OpenContainer => tessera::shell::open_container(&path, is_dir),
        };
        match outcome {
            Ok(()) => self.set_status(match action {
                FileManagerAction::Select => {
                    lang.t("Revealed in the file manager.", "已在文件管理器中定位。")
                }
                FileManagerAction::OpenContainer => {
                    lang.t("Opened the containing folder.", "已打开所在文件夹。")
                }
            }),
            Err(err) => {
                let message = match lang {
                    tessera::i18n::Lang::En => {
                        format!("Could not open the file manager: {err}")
                    }
                    tessera::i18n::Lang::ZhCn => format!("无法打开文件管理器：{err}"),
                };
                self.set_error(message)
            }
        }
    }

    // ----- filters ------------------------------------------------------

    pub fn apply_filter(&mut self) {
        let text = self.view().filter_text.clone();
        let lang = self.lang;
        let (filter, errors) = Filter::parse_with_errors(&text);
        // The parser reports English messages; the Chinese UI rebuilds them
        // from the same unknown tokens so the dynamic text stays localized.
        let filter_errors: Vec<String> = match lang {
            tessera::i18n::Lang::En => errors,
            tessera::i18n::Lang::ZhCn => filter
                .unknown
                .iter()
                .map(|token| format!("无法识别的标记：{token}"))
                .collect(),
        };
        let index = self.active;
        let view = &mut self.views[index];
        view.filter = filter;
        view.filter_errors = filter_errors;
        view.filter_key = None;
    }

    pub fn clear_filter(&mut self) {
        let index = self.active;
        self.views[index].filter_text.clear();
        self.apply_filter();
    }

    pub(crate) fn ensure_filtered(&mut self, index: usize) {
        // Filter weights only change with tree content, not with the preview
        // refresh cadence; keying on `tree_version` avoids a full-tree walk
        // every 260 ms while a large scan is still running.
        let generation = self.tree_version;
        let Some(tree) = &self.tree else {
            return;
        };
        if index >= self.views.len() {
            return;
        }
        let view = &mut self.views[index];
        let key = (generation, view.filter_text.clone());
        if view.filter_key.as_ref() == Some(&key) {
            return;
        }
        view.filtered = filtered_sizes(tree, &view.filter);
        view.filter_key = Some(key);
    }

    // ----- status -------------------------------------------------------

    /// Transient informational message (neutral colour, dims after 8 s).
    pub fn set_status(&mut self, message: impl Into<String>) {
        self.set_status_kind(StatusKind::Info, message);
    }

    /// Transient success confirmation (completion colour, dims after 8 s).
    pub fn set_success(&mut self, message: impl Into<String>) {
        self.set_status_kind(StatusKind::Success, message);
    }

    /// Transient failure report. Never dims with age — an error must stay
    /// readable for as long as it is on screen.
    pub fn set_error(&mut self, message: impl Into<String>) {
        self.set_status_kind(StatusKind::Error, message);
    }

    fn set_status_kind(&mut self, kind: StatusKind, message: impl Into<String>) {
        self.status = Some(StatusMessage {
            kind,
            text: message.into(),
            at: Instant::now(),
        });
    }

    /// Publishes the persistent completion badge for a finished scan.
    pub(crate) fn set_completion(&mut self, badge: CompletionBadge) {
        self.completion = Some(badge);
    }

    /// Drops the completion badge: the tree on screen is no longer a finished
    /// scan (new scan started, cached scan opened, snapshot restored/failed).
    pub(crate) fn clear_completion(&mut self) {
        self.completion = None;
    }
}
