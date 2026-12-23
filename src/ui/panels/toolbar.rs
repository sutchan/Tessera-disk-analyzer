use eframe::egui::{self, RichText};

use crate::app::{App, ViewLayout};
use crate::ui::theme::Palette;

use super::toolbar_metrics as m;
use super::{toolbar_actions, toolbar_export};

pub fn toolbar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    egui::Panel::top("toolbar")
        .exact_size(m::HEIGHT)
        .frame(
            egui::Frame::NONE
                .fill(palette.panel)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 10,
                    top: 7,
                    bottom: 7,
                }),
        )
        .show(ui, |ui| {
            let _ = row(app, ui);
        });
}

/// 工具栏单行内容。抽成独立函数，`m::layout` 的窄窗分档与抽屉唤出按钮
/// 都在这一处，测试也能复用同一布局（见 `narrow_row_still_fits`）。
///
/// 返回右侧按钮簇的水平余量：`簇左缘 - 簇前游标`，负值表示它与左侧控件重叠。
/// 正常绘制忽略它，测试用它守住窄窗档不被抽屉唤出按钮挤出屏幕。
fn row(app: &mut App, ui: &mut egui::Ui) -> f32 {
    let palette = app.palette;
    ui.horizontal(|ui| {
        // 窄窗分档：一档决定品牌、视图切换与按钮预留，见 toolbar_metrics。
        let layout = m::layout(ui.available_width());
        if layout.compact {
            // 窄窗档收紧行内间距（7 → 4），腾出的宽度正好装下抽屉唤出按钮。
            ui.spacing_mut().item_spacing.x = m::NARROW_SPACING;
        }
        if layout.brand_mark {
            let mark = ui
                .push_id("toolbar-brand-mark", |ui| {
                    crate::ui::brand::app_icon(ui, 20.0)
                })
                .inner;
            if mark
                .on_hover_text(app.lang.t(
                    "Tessera — double-click to scan the next disk volume",
                    "Tessera — 双击扫描下一个磁盘卷",
                ))
                .double_clicked()
            {
                app.cycle_volume();
            }
            ui.add_space(5.0);
        }
        if layout.brand_name {
            let brand = ui
                .push_id("toolbar-brand", |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tessera::APP_NAME)
                                .size(19.0)
                                .strong()
                                .color(palette.accent),
                        )
                        .sense(egui::Sense::click()),
                    )
                })
                .inner
                .on_hover_text(app.lang.t(
                    "Double-click to scan the next disk volume",
                    "双击扫描下一个磁盘卷",
                ));
            if brand.double_clicked() {
                app.cycle_volume();
            }
            ui.add_space(4.0);
        }
        toolbar_actions::volume_switch(app, ui);
        ui.add_space(6.0);

        let scanning = app.scanner.is_some();
        let input_width = (ui.available_width() - layout.buttons_width)
            .clamp(layout.input_min_width, m::INPUT_MAX_WIDTH);
        let response = ui.add_sized(
            [input_width, m::ROW_HEIGHT],
            egui::TextEdit::singleline(&mut app.path_input)
                .id_salt("scan-path-input")
                .hint_text(app.lang.t("Folder or file to scan", "要扫描的文件夹或文件"))
                .margin(egui::Margin::symmetric(6, 4)),
        );
        let response = match path_hover_text(&app.path_input, input_width, app.lang) {
            Some(hint) => response.on_hover_text(hint),
            None => response,
        };
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

        let primary = if scanning {
            ui.push_id("toolbar-stop", |ui| {
                ui.add_sized(
                    [m::PRIMARY_BUTTON_WIDTH, m::ROW_HEIGHT],
                    egui::Button::new(
                        RichText::new(app.lang.t("Stop", "停止")).color(palette.error),
                    )
                    .fill(palette.panel_alt)
                    .stroke(egui::Stroke::new(1.0, palette.error)),
                )
            })
            .inner
            .on_hover_text(app.lang.t("Stop the current scan", "停止当前扫描"))
        } else {
            ui.push_id("toolbar-scan", |ui| {
                ui.add_sized(
                    [m::PRIMARY_BUTTON_WIDTH, m::ROW_HEIGHT],
                    egui::Button::new(
                        RichText::new(app.lang.t("Scan", "扫描"))
                            .strong()
                            .color(palette.text),
                    )
                    .fill(palette.accent_soft)
                    .stroke(egui::Stroke::new(1.0, palette.accent)),
                )
            })
            .inner
            .on_hover_text(app.lang.t("Scan the path on the left", "扫描左侧路径"))
        };
        if enter {
            toolbar_actions::submit_path(app);
        } else if primary.clicked() {
            if scanning {
                app.stop_scan();
            } else {
                toolbar_actions::submit_path(app);
            }
        }

        if ui
            .push_id("toolbar-open", |ui| ui.button(app.lang.t("Open…", "打开…")))
            .inner
            .clicked()
        {
            app.open_picker();
        }

        toolbar_export::export_menu(app, ui);

        ui.separator();
        if layout.inline_views {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for variant in ViewLayout::ALL {
                    let selected = app.layout == variant;
                    if ui
                        .push_id(("toolbar-view-layout", variant.count()), |ui| {
                            ui.selectable_label(selected, RichText::new(variant.label()).size(11.0))
                        })
                        .inner
                        .on_hover_text(variant.description(app.lang))
                        .clicked()
                    {
                        app.set_layout(variant);
                    }
                }
            });
        } else {
            view_layout_combo(app, ui, layout.compact);
        }
        let cursor_before = ui.cursor().min.x;
        let group = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toolbar_actions::settings_button(app, ui);
            toolbar_actions::help_icon(app, ui);
            // 窄窗下折叠的侧栏/详情改为抽屉，工具栏留一个唤出入口（见 drawer_toggles）。
            drawer_toggles(app, ui);
        });
        group.response.rect.left() - cursor_before
    })
    .inner
}

/// 窄窗（窗口宽度 < 700 pt）下，被折叠的面板在工具栏留一个唤出按钮。
///
/// 只在对应面板"用户设置要显示、但因窄窗被折叠"时出现：用户自己在设置里
/// 关掉的面板不提供抽屉入口，避免看起来像绕过了设置。
fn drawer_toggles(app: &mut App, ui: &mut egui::Ui) {
    if !crate::ui::drawer::should_collapse(ui.ctx().content_rect().width()) {
        return;
    }
    let palette = app.palette;
    let lang = app.lang;
    // 右侧簇是 right_to_left 布局：先添加的先出现在右边。
    // 详情面板没有扫描结果时本就不显示内容（常驻模式同样空白），所以不给入口。
    if app.settings.show_details && app.tree.is_some() {
        let tip = if app.details_drawer_open {
            lang.t("Collapse the details drawer", "收起详情抽屉")
        } else {
            lang.t("Show details", "显示详情")
        };
        if drawer_toggle(
            ui,
            palette,
            "toolbar-details-drawer",
            "‹",
            app.details_drawer_open,
            tip,
        ) {
            app.details_drawer_open = !app.details_drawer_open;
        }
    }
    if app.settings.show_sidebar {
        let tip = if app.sidebar_drawer_open {
            lang.t("Collapse the sidebar drawer", "收起侧栏抽屉")
        } else {
            lang.t("Show sidebar", "显示侧栏")
        };
        if drawer_toggle(
            ui,
            palette,
            "toolbar-sidebar-drawer",
            "›",
            app.sidebar_drawer_open,
            tip,
        ) {
            app.sidebar_drawer_open = !app.sidebar_drawer_open;
        }
    }
}

/// 单个抽屉唤出按钮：紧凑 24×24，与顶栏帮助按钮同一套描边语言；打开中高亮。
fn drawer_toggle(
    ui: &mut egui::Ui,
    palette: Palette,
    id: &str,
    glyph: &str,
    open: bool,
    tooltip: &str,
) -> bool {
    let (fill, stroke, ink) = if open {
        (
            palette.accent_soft,
            egui::Stroke::new(1.0, palette.accent),
            palette.accent,
        )
    } else {
        (
            palette.panel_alt,
            egui::Stroke::new(1.0, palette.border),
            palette.dim,
        )
    };
    ui.push_id(id, |ui| {
        ui.add_sized(
            [m::DRAWER_TOGGLE_WIDTH, m::ROW_HEIGHT],
            egui::Button::new(RichText::new(glyph).size(15.0).strong().color(ink))
                .fill(fill)
                .stroke(stroke),
        )
    })
    .inner
    .on_hover_text(tooltip)
    .clicked()
}

/// 视图切换在窄窗折叠成下拉，避免 3 个 selectable_label 把主操作挤出屏幕。
/// 窄窗档（`compact`）进一步收窄，给抽屉唤出按钮让位。
fn view_layout_combo(app: &mut App, ui: &mut egui::Ui, compact: bool) {
    let lang = app.lang;
    ui.push_id("toolbar-view-layout-combo", |ui| {
        let mut chosen = app.layout;
        let response = egui::ComboBox::from_id_salt("toolbar-view-layout-select")
            .selected_text(
                RichText::new(format!(
                    "{} {}",
                    lang.t("Views", "视图"),
                    app.layout.label()
                ))
                .size(11.0),
            )
            .width(if compact {
                m::VIEW_COMBO_WIDTH_TIGHT
            } else {
                m::VIEW_COMBO_WIDTH
            })
            .show_ui(ui, |ui| {
                for variant in ViewLayout::ALL {
                    ui.selectable_value(
                        &mut chosen,
                        variant,
                        format!("{} · {}", variant.label(), variant.description(lang)),
                    );
                }
            })
            .response;
        response.on_hover_text(lang.t(
            "How many treemap views share the scan",
            "多少个视图共享同一份扫描结果",
        ));
        if chosen != app.layout {
            app.set_layout(chosen);
        }
    });
}

/// 路径框收缩后显示不下的路径，悬停可看全文。
fn path_hover_text(path: &str, field_width: f32, lang: tessera::i18n::Lang) -> Option<String> {
    if path.is_empty() || text_fits(path, field_width, 12.5) {
        return None;
    }
    Some(format!(
        "{path}\n{}",
        lang.t("Hover to read the full path", "悬停查看完整路径")
    ))
}

fn text_fits(text: &str, width: f32, font_size: f32) -> bool {
    let needed: f32 = text
        .chars()
        .map(|ch| crate::ui::text::char_width(ch, font_size))
        .sum();
    needed + 12.0 <= width
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 带树的最小 `App`：详情唤出按钮只在有扫描结果时出现，测最宽的情形。
    fn app_with_tree() -> App {
        let mut app = crate::app::test_support::test_app();
        app.tree = Some(std::sync::Arc::new(crate::app::test_support::sample_tree(
            "/tmp/root",
        )));
        app
    }

    /// 无头跑一帧顶栏单行，返回右侧按钮簇的水平余量（负值 = 与左侧控件重叠）。
    fn row_slack(screen_width: f32, app: &mut App) -> f32 {
        let ctx = egui::Context::default();
        crate::ui::theme::apply(&ctx, crate::ui::theme::ThemeMode::Dark);
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(screen_width, 600.0),
            )),
            ..Default::default()
        };
        let mut slack = f32::NAN;
        let mut output = ctx.run_ui(raw, |ui| {
            // 顶栏左右内边距各 10，行宽 = 窗口宽 - 20。
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(screen_width - 20.0, m::HEIGHT),
                )),
                |ui| {
                    slack = row(app, ui);
                },
            );
        });
        output.textures_delta.clear();
        slack
    }

    #[test]
    fn narrow_row_still_fits_with_the_drawer_toggles() {
        // 抽屉在下探到 700 pt 以下后出现，并和侧栏/详情按钮一起挤在这行里。
        // 余量必须非负：否则抽屉唤出按钮会压在视图下拉上。
        for screen in [699.0_f32, 690.0, 680.0] {
            let mut app = app_with_tree();
            let slack = row_slack(screen, &mut app);
            assert!(
                slack >= 0.0,
                "screen {screen}: 顶栏右侧簇与左侧控件重叠 {:.1} px",
                -slack
            );
        }
    }

    #[test]
    fn drawer_toggles_only_enter_the_row_in_narrow_windows() {
        let mut wide = app_with_tree();
        let wide_slack = row_slack(1400.0, &mut wide);
        let mut wide_no_panels = app_with_tree();
        wide_no_panels.settings.show_sidebar = false;
        wide_no_panels.settings.show_details = false;
        let wide_no_panels_slack = row_slack(1400.0, &mut wide_no_panels);
        assert!(
            (wide_slack - wide_no_panels_slack).abs() < 0.5,
            "宽窗不出现抽屉唤出按钮：{wide_slack} vs {wide_no_panels_slack}"
        );

        // 窄窗：两个唤出按钮（含行内间距）确实占进了这一行。
        let mut narrow = app_with_tree();
        let narrow_slack = row_slack(690.0, &mut narrow);
        let mut narrow_no_panels = app_with_tree();
        narrow_no_panels.settings.show_sidebar = false;
        narrow_no_panels.settings.show_details = false;
        let narrow_no_panels_slack = row_slack(690.0, &mut narrow_no_panels);
        let expected = 2.0 * (m::DRAWER_TOGGLE_WIDTH + m::NARROW_SPACING);
        assert!(
            (narrow_no_panels_slack - narrow_slack - expected).abs() < 1.0,
            "两个唤出按钮应占 {expected} px，实际差 {:.1} px（{narrow_no_panels_slack} vs {narrow_slack}）",
            narrow_no_panels_slack - narrow_slack
        );
    }

    /// 详情没有扫描结果时不提供唤出按钮（常驻模式同样是空白面板），
    /// 侧栏只要用户设置显示就仍在（卷/标签/缓存不依赖树）。
    #[test]
    fn details_toggle_needs_a_tree_but_the_sidebar_one_does_not() {
        let mut with_tree = app_with_tree();
        let mut empty = crate::app::test_support::test_app();
        let with_tree_slack = row_slack(690.0, &mut with_tree);
        let empty_slack = row_slack(690.0, &mut empty);
        let one_button = m::DRAWER_TOGGLE_WIDTH + m::NARROW_SPACING;
        assert!(
            (empty_slack - with_tree_slack - one_button).abs() < 1.0,
            "空状态应少一个详情按钮（{:.1} px）：{empty_slack} vs {with_tree_slack}",
            empty_slack - with_tree_slack
        );
    }

    #[test]
    fn short_paths_need_no_tooltip() {
        assert!(path_hover_text("C:\\Users", 200.0, tessera::i18n::Lang::En).is_none());
        assert!(path_hover_text("", 40.0, tessera::i18n::Lang::ZhCn).is_none());
    }

    #[test]
    fn squeezed_paths_expose_their_full_text_on_hover() {
        let path = "C:\\Users\\someone\\Documents\\very-long-project-folder\\build\\output";
        let hint = path_hover_text(path, 84.0, tessera::i18n::Lang::En)
            .expect("a clipped path keeps a tooltip");
        assert!(hint.starts_with(path), "tooltip was: {hint}");
        assert!(hint.contains("full path"), "tooltip was: {hint}");

        let zh = path_hover_text(path, 84.0, tessera::i18n::Lang::ZhCn).unwrap();
        assert!(zh.contains("悬停查看完整路径"), "tooltip was: {zh}");
    }

    #[test]
    fn cjk_paths_are_measured_as_square_glyphs() {
        let path = "C:\\用户\\文档\\很长的文件夹名字\\项目\\输出结果\\最终版本";
        assert!(
            !text_fits(path, 120.0, 12.5),
            "12 CJK glyphs do not fit 120 px"
        );
        assert!(text_fits("C:\\a", 120.0, 12.5));
    }
}
