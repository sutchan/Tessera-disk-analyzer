//! Headless egui frames for the toolbar row. Helpers live here; the actual
//! cases are grouped by concern in `toolbar/tests/`.

use super::path_field::text_fits;
use super::*;

mod layout;
mod menus;
mod path;

/// 带树的最小 `App`：详情唤出按钮只在有扫描结果时出现，测最宽的情形。
fn app_with_tree() -> App {
    let mut app = crate::app::test_support::test_app();
    app.tree = Some(std::sync::Arc::new(crate::app::test_support::sample_tree(
        "/tmp/root",
    )));
    app
}

/// 收集本帧绘制的所有文本及其位置，供测试断言菜单项存在 / 模拟点击。
fn painted_texts(output: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(text) => out.push((
                text.galley.text().to_string(),
                egui::Rect::from_min_size(text.pos, text.galley.size()),
            )),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// 无头跑一帧顶栏单行，返回右侧按钮簇的水平余量（负值 = 与左侧控件重叠）
/// 以及本帧绘制出的文本。同一个 `ctx` 可连续跑帧以模拟弹层交互。
fn row_frame(
    ctx: &egui::Context,
    screen_width: f32,
    app: &mut App,
    click: Option<egui::Pos2>,
) -> (f32, Vec<(String, egui::Rect)>) {
    crate::ui::theme::apply(ctx, crate::ui::theme::ThemeMode::Dark);
    let mut events = Vec::new();
    if let Some(pos) = click {
        events.push(egui::Event::PointerMoved(pos));
        events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        });
    }
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(screen_width, 600.0),
        )),
        events,
        ..Default::default()
    };
    let mut slack = f32::NAN;
    let mut output = ctx.run_ui(raw, |ui| {
        // 顶栏左右内边距各 10，行宽 = 窗口宽 - 20。
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(screen_width - m::ROW_MARGINS, m::HEIGHT),
            )),
            |ui| {
                slack = row(app, ui);
            },
        );
    });
    let texts = painted_texts(&output);
    output.textures_delta.clear();
    (slack, texts)
}

fn row_slack(screen_width: f32, app: &mut App) -> f32 {
    let ctx = egui::Context::default();
    row_frame(&ctx, screen_width, app, None).0
}

fn text_center(texts: &[(String, egui::Rect)], needle: &str) -> Option<egui::Pos2> {
    texts
        .iter()
        .find(|(text, _)| text == needle)
        .map(|(_, rect)| rect.center())
}
