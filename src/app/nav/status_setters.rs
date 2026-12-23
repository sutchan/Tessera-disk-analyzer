//! Status message / completion badge writers.

use std::time::Instant;

use super::super::{App, CompletionBadge, StatusKind, StatusMessage};

impl App {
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
