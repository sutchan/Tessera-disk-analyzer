//! Persistence and text parsing for the color-tag set.

use std::io;

use super::config::parse_color;
use super::{Tag, TagSet, COLORS};

impl TagSet {
    pub fn parse(text: &str) -> Self {
        let mut set = Self::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(3, '|');
            let label = parts.next().unwrap_or("").trim();
            let color = parts.next().unwrap_or("").trim();
            let rule = parts.next().unwrap_or("").trim();
            if label.is_empty() || rule.is_empty() {
                continue;
            }
            let color = parse_color(color).unwrap_or(COLORS[set.len() % COLORS.len()]);
            // Reuse `add` so hand-edited files cannot bypass the delimiter
            // checks and later corrupt the serialized format.
            if !set.add(Tag::new(label, color, rule)) {
                continue;
            }
            if set.full() {
                break;
            }
        }
        set
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from(
            "# Tessera color tags: label | RRGGBB | filter rule\n\
             # Rules use the filter syntax: >10mb, *.mp4, type:video, name:cache, dir\n",
        );
        for tag in self.tags() {
            out.push_str(&format!(
                "{} | {:06x} | {}\n",
                tag.label.trim(),
                tag.color,
                tag.rule()
            ));
        }
        out
    }

    pub fn load(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn load_or_default(path: &std::path::Path) -> Self {
        if path.exists() {
            Self::load(path)
        } else {
            Self::defaults()
        }
    }

    pub fn save(&self, path: &std::path::Path) -> io::Result<()> {
        crate::persist::write_atomic(path, self.to_text().as_bytes())
    }

    pub fn defaults() -> Self {
        // Construct through `add` so the private field cannot be bypassed and
        // the MAX_TAGS guard stays the single source of truth.
        let mut set = Self::default();
        for (label, color, rule) in [
            ("Videos", COLORS[0], "type:video"),
            ("Caches", COLORS[1], "name:cache"),
            ("Big files", COLORS[2], ">500mb"),
        ] {
            set.add(Tag::new(label, color, rule));
        }
        set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_three_tags() {
        let set = TagSet::defaults();
        assert_eq!(set.len(), 3);
        assert_eq!(set.tag(0).unwrap().label, "Videos");
    }
}
