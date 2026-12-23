//! Escape overlay-priority tests.

use eframe::egui;

use crate::app::test_support::test_app;

use super::{escape_action, EscapeAction};

#[test]
fn escape_closes_topmost_overlay_first() {
    // Draw order in `App::ui`: picker → export → tags → settings → help.
    assert_eq!(
        escape_action(true, true, true, true, true),
        EscapeAction::CloseHelp
    );
    assert_eq!(
        escape_action(false, true, true, true, true),
        EscapeAction::CloseSettings
    );
    assert_eq!(
        escape_action(false, false, true, true, true),
        EscapeAction::CloseTags
    );
    assert_eq!(
        escape_action(false, false, false, true, true),
        EscapeAction::CloseExport
    );
    assert_eq!(
        escape_action(false, false, false, false, true),
        EscapeAction::ClosePicker
    );
}

#[test]
fn escape_falls_back_to_going_up() {
    assert_eq!(
        escape_action(false, false, false, false, false),
        EscapeAction::GoUp
    );
}

#[test]
fn typing_in_a_text_field_suppresses_keyboard_shortcuts() {
    // 文本框获得键盘焦点时，F5 / Ctrl+O / Ctrl+4 都让给输入，不触发重扫或换布局。
    let ctx = egui::Context::default();
    let mut app = test_app();
    let input = egui::RawInput {
        events: vec![
            egui::Event::Key {
                key: egui::Key::F5,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Key {
                key: egui::Key::Num4,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            },
        ],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        let mut text = String::new();
        ui.add(egui::TextEdit::singleline(&mut text))
            .request_focus();
        assert!(ui.ctx().egui_wants_keyboard_input());
        app.handle_keys(ui.ctx());
    });
    output.textures_delta.clear();
    assert!(app.pending_scan.is_none(), "F5 不应在输入时启动重扫");
    assert!(!app.picker_open, "Ctrl+O 不应在输入时弹选择器");
    assert_eq!(app.layout, crate::app::ViewLayout::One);
}

#[test]
fn shortcuts_work_when_no_widget_owns_the_keyboard() {
    let ctx = egui::Context::default();
    let mut app = test_app();
    let input = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::F5,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        app.handle_keys(ui.ctx());
    });
    output.textures_delta.clear();
    assert!(app.pending_scan.is_some(), "F5 应照常请求重扫");
}

#[test]
fn each_overlay_is_closed_when_it_is_the_only_one() {
    assert_eq!(
        escape_action(true, false, false, false, false),
        EscapeAction::CloseHelp
    );
    assert_eq!(
        escape_action(false, true, false, false, false),
        EscapeAction::CloseSettings
    );
    assert_eq!(
        escape_action(false, false, true, false, false),
        EscapeAction::CloseTags
    );
    assert_eq!(
        escape_action(false, false, false, true, false),
        EscapeAction::CloseExport
    );
    assert_eq!(
        escape_action(false, false, false, false, true),
        EscapeAction::ClosePicker
    );
}
