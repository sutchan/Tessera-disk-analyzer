//! View/layout switching and the narrow-window drawer runtime flags.

use super::super::state::View;
use super::super::state::ViewLayout;
use super::App;

impl App {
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
