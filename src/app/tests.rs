//! Tests for the narrow-window drawer state machine and Escape routing.

use eframe::egui;

use super::test_support::test_app;
use super::Settings;

fn escape_pressed() -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    }
}

#[test]
fn widening_the_window_clears_the_drawers_but_not_the_settings() {
    let mut app = test_app();
    app.sidebar_drawer_open = true;
    app.details_drawer_open = true;

    app.normalize_drawers(true);
    assert!(app.sidebar_drawer_open && app.details_drawer_open);
    assert_eq!(app.settings, Settings::default(), "抽屉状态不写回设置");

    // 窗口拉宽：抽屉状态清零，回到常驻面板；用户设置原样保留。
    app.normalize_drawers(false);
    assert!(!app.sidebar_drawer_open);
    assert!(!app.details_drawer_open);
    assert!(app.settings.show_sidebar && app.settings.show_details);
}

#[test]
fn panels_hidden_in_the_settings_never_keep_a_drawer() {
    let mut app = test_app();
    app.settings.show_sidebar = false;
    app.sidebar_drawer_open = true;
    app.details_drawer_open = true;

    app.normalize_drawers(true);
    assert!(!app.sidebar_drawer_open, "设置里隐藏的侧栏不该留抽屉开关");
    assert!(app.details_drawer_open, "设置里仍显示的详情不受影响");
}

#[test]
fn drawer_flags_are_runtime_only() {
    // 抽屉开关只活在 App 上：切换它不改变持久化的面板可见性设置。
    let mut app = test_app();
    let before = app.settings;
    app.sidebar_drawer_open = true;
    app.details_drawer_open = true;
    assert_eq!(app.settings, before);
    assert!(app.drawer_open());
    app.close_drawers();
    assert!(!app.drawer_open());
    assert_eq!(app.settings, before);
}

#[test]
fn escape_closes_an_open_drawer() {
    let ctx = egui::Context::default();
    let mut app = test_app();
    app.sidebar_drawer_open = true;

    let mut output = ctx.run_ui(escape_pressed(), |_ui| {
        app.close_drawer_on_escape(&ctx, true);
    });
    output.textures_delta.clear();
    assert!(!app.drawer_open(), "Esc 应先把抽屉收起");
}

#[test]
fn escape_leaves_the_drawer_alone_under_a_dialog_or_a_wide_window() {
    let ctx = egui::Context::default();

    // 有模态对话框时让对话框先关（与 escape_action 的层级顺序一致）。
    let mut app = test_app();
    app.sidebar_drawer_open = true;
    app.settings_open = true;
    let mut output = ctx.run_ui(escape_pressed(), |_ui| {
        app.close_drawer_on_escape(&ctx, true);
    });
    output.textures_delta.clear();
    assert!(app.drawer_open(), "对话框打开时抽屉不抢 Esc");

    // 宽窗下抽屉本就不该存在，也不该消费 Esc（留给 go_up）。
    let mut app = test_app();
    app.sidebar_drawer_open = true;
    let mut output = ctx.run_ui(escape_pressed(), |_ui| {
        app.close_drawer_on_escape(&ctx, false);
    });
    output.textures_delta.clear();
    assert!(app.drawer_open(), "宽窗不走抽屉分支");
}
