use super::*;

use std::time::{Duration, Instant};

use tessera::tags::{self, Tag};

use crate::ui::dialogs::TagDialog;

/// 预览期标签命中的防抖窗口。
///
/// 预览每 260 ms 换一次树，`TagSet::hits` 是 O(N×T)（8 标签 × 百万节点 ≈
/// 800 万次匹配 + 16 MB 分配）。窗口内的预览刷新只置脏，最多每 500 ms 真正
/// 重算一次。手动标签编辑不走这条路径，始终同步即时重算。
pub(crate) const TAG_DEBOUNCE: Duration = Duration::from_millis(500);

impl App {
    // ----- tags ---------------------------------------------------------

    /// 立即重算标签命中。手动编辑标签（`add_tag` / `remove_tag`）与完整结果
    /// 安装走这里，保证 `frame_cache.rs` 要求的「标签编辑即时生效」。
    pub fn recompute_tags(&mut self) {
        self.recompute_tags_at(Instant::now());
    }

    fn recompute_tags_at(&mut self, now: Instant) {
        self.tag_hits = match &self.tree {
            Some(tree) => self.tags.hits(tree),
            None => Vec::new(),
        };
        self.tag_dirty = false;
        self.last_tag_recompute = now;
    }

    /// 预览换树后只置脏：真正的重算交给 [`App::flush_preview_tags`]。
    pub(crate) fn mark_tags_dirty(&mut self) {
        self.tag_dirty = true;
    }

    /// 在防抖窗口允许时落地一次重算；返回是否真的跑了整树 `hits`。
    pub(crate) fn flush_preview_tags(&mut self, now: Instant) -> bool {
        if !self.tag_dirty {
            return false;
        }
        if now.saturating_duration_since(self.last_tag_recompute) < TAG_DEBOUNCE {
            return false;
        }
        self.recompute_tags_at(now);
        true
    }

    pub fn add_tag(&mut self, dialog: &TagDialog) -> Result<(), String> {
        if self.tags.full() {
            return Err(match self.lang {
                tessera::i18n::Lang::En => {
                    format!("At most {} tags — remove one first.", tags::MAX_TAGS)
                }
                tessera::i18n::Lang::ZhCn => {
                    format!("最多 {} 个标签 — 请先删除一个。", tags::MAX_TAGS)
                }
            });
        }
        let tag = Tag::new(dialog.label.trim(), dialog.color, &dialog.rule);
        if dialog.label.trim().is_empty() {
            return Err(self
                .lang
                .t("Give the tag a short name.", "请给标签起一个简短名称。")
                .to_string());
        }
        if tag.rule().is_empty() {
            return Err(self
                .lang
                .t(
                    "A tag needs a filter rule, e.g. name:cache or type:video.",
                    "标签需要过滤规则，例如 name:cache 或 type:video。",
                )
                .to_string());
        }
        // Persist first, then publish. A failed write leaves the old set intact
        // and the dialog reports the real error instead of "tag added".
        let mut next = self.tags.clone();
        if !next.add(tag) {
            return Err(self
                .lang
                .t("That tag could not be added.", "无法添加该标签。")
                .to_string());
        }
        next.save(&tags::config_path())
            .map_err(|err| self.tag_save_error(err))?;
        self.tags = next;
        self.recompute_tags();
        Ok(())
    }

    pub fn remove_tag(&mut self, index: usize) {
        let mut next = self.tags.clone();
        next.remove(index);
        match next.save(&tags::config_path()) {
            Ok(()) => {
                self.tags = next;
                self.recompute_tags();
            }
            Err(err) => {
                let message = self.tag_save_error(err);
                self.set_error(message);
            }
        }
    }

    fn tag_save_error(&self, err: std::io::Error) -> String {
        match self.lang {
            tessera::i18n::Lang::En => format!("Could not save tags: {err}"),
            tessera::i18n::Lang::ZhCn => format!("无法保存标签：{err}"),
        }
    }
}
