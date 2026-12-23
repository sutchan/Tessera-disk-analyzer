//! Query syntax for narrowing the treemap, modelled on SpaceSniffer's filter
//! box but deliberately small.
//!
//! Supported tokens (all ANDed together):
//!
//! | token                  | meaning                                   |
//! |------------------------|-------------------------------------------|
//! | `>10mb` `<500kb`       | size bounds                               |
//! | `*.mp4` `ext:mp4,mkv`  | file extension                            |
//! | `type:video,audio`     | category (see [`Category`])               |
//! | `name:cache`           | case-insensitive substring of the name    |
//! | `dir` `file`           | restrict to folders or files              |
//! | `anything else`        | shorthand for `name:anything else`        |
//!
//! `"quoted text"` keeps spaces inside a single token.

use crate::model::{extension_of, Category, Node, NodeKind};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub raw: String,
    pub min_size: Option<u64>,
    pub min_inclusive: bool,
    pub max_size: Option<u64>,
    pub max_inclusive: bool,
    pub categories: Vec<Category>,
    pub exts: Vec<String>,
    pub name: Option<String>,
    pub kind: Option<NodeKind>,
    pub unknown: Vec<String>,
}

impl Filter {
    pub fn is_empty(&self) -> bool {
        self.min_size.is_none()
            && self.max_size.is_none()
            && self.categories.is_empty()
            && self.exts.is_empty()
            && self.name.is_none()
            && self.kind.is_none()
            && self.unknown.is_empty()
    }

    /// Whether a single node satisfies the filter on its own.
    pub fn matches(&self, node: &Node) -> bool {
        if !self.unknown.is_empty() {
            return false;
        }
        if let Some(kind) = self.kind {
            if node.kind != kind {
                return false;
            }
        }
        if let Some(min) = self.min_size {
            if node.size < min || (!self.min_inclusive && node.size == min) {
                return false;
            }
        }
        if let Some(max) = self.max_size {
            if node.size > max || (!self.max_inclusive && node.size == max) {
                return false;
            }
        }
        if let Some(name) = &self.name {
            if !contains_ignore_ascii_case(&node.name, name) {
                return false;
            }
        }
        if node.kind == NodeKind::File {
            if !self.exts.is_empty() {
                let ext = extension_of(&node.name);
                if !self.exts.iter().any(|e| e == &ext) {
                    return false;
                }
            }
            if !self.categories.is_empty() && !self.categories.contains(&node.category) {
                return false;
            }
        } else if !self.exts.is_empty() || !self.categories.is_empty() {
            // Folders can only match through their contents; the caller uses
            // `filtered_sizes` to decide whether that subtree has any hit.
            return false;
        }
        true
    }

    /// Like [`Filter::parse`], but also returns one message per unrecognized
    /// token so the UI can surface syntax errors next to the input.
    ///
    /// Messages are English; the GUI localizes them from `filter.unknown` when
    /// the interface language is not English.
    pub fn parse_with_errors(raw: &str) -> (Self, Vec<String>) {
        let filter = Self::parse(raw);
        let errors = filter
            .unknown
            .iter()
            .map(|token| format!("Unrecognized token: {token}"))
            .collect();
        (filter, errors)
    }

    /// One line describing the active filter for the status bar.
    pub fn describe(&self) -> String {
        self.describe_for(crate::i18n::Lang::En)
    }

    /// Localized one-line description used by the GUI.
    pub fn describe_for(&self, lang: crate::i18n::Lang) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(kind) = self.kind {
            parts.push(kind.label_for(lang).to_string());
        }
        if let Some(min) = self.min_size {
            let op = if self.min_inclusive { "≥" } else { ">" };
            parts.push(format!("{op} {}", crate::format::human_size(min)));
        }
        if let Some(max) = self.max_size {
            let op = if self.max_inclusive { "≤" } else { "<" };
            parts.push(format!("{op} {}", crate::format::human_size(max)));
        }
        if !self.exts.is_empty() {
            parts.push(format!("*.{}", self.exts.join("/*.")));
        }
        if !self.categories.is_empty() {
            let labels: Vec<&str> = self
                .categories
                .iter()
                .map(|category| category.label_for(lang))
                .collect();
            parts.push(labels.join(" + "));
        }
        if let Some(name) = &self.name {
            parts.push(format!("\"{name}\""));
        }
        if !self.unknown.is_empty() {
            parts.push(format!(
                "{}: {}",
                lang.t("unrecognized", "未识别"),
                self.unknown.join(" ")
            ));
        }
        if parts.is_empty() {
            lang.t("all entries", "全部条目").to_string()
        } else {
            parts.join(" · ")
        }
    }
}

/// Bytes per node that survive the filter. Folders normally sum matching
/// files, but a folder-only filter keeps a folder's own subtree size so that
/// `dir` / `folder` does not collapse every tile to zero.
mod builder;
mod parse;
mod sizes;
use parse::contains_ignore_ascii_case;
pub use sizes::filtered_sizes;

#[cfg(test)]
mod tests;
