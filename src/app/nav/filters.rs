//! Per-view filter parsing and the whole-tree filtered-weight cache.

use tessera::filter::{filtered_sizes, Filter};

use super::super::App;

impl App {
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
        // `tree_version` 是树内容版本：只在内容指纹变化或换入完整树时递增，
        // 内容相同的连续预览不会重跑整树 `filtered_sizes`。
        let version = self.tree_version;
        let Some(tree) = &self.tree else {
            return;
        };
        if index >= self.views.len() {
            return;
        }
        let view = &mut self.views[index];
        // 命中路径不克隆过滤文本：每帧每视图省一次 String 分配。
        let cached = view
            .filter_key
            .as_ref()
            .is_some_and(|(cached_version, text)| {
                *cached_version == version && text == &view.filter_text
            });
        if cached {
            return;
        }
        view.filtered = filtered_sizes(tree, &view.filter);
        view.filter_key = Some((version, view.filter_text.clone()));
    }
}
