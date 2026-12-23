use eframe::egui::{self, RichText};

use crate::app::{App, Settings};

use tabs::{next_reset_confirmation, ResetConfirmation, SettingsTab};

mod tabs;

#[cfg(test)]
mod tests;

mod sections;

pub fn settings(app: &mut App, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }
    let lang = app.lang;
    let palette = app.palette;
    let mut open = true;
    let mut close = false;
    let mut reset = false;
    let mut draft = app.settings;
    let mut tab = SettingsTab::from_index(app.settings_tab);

    // Confirmation is superficial UI state; egui's id-typed map keeps it
    // across frames without adding a field to App.
    let reset_id = egui::Id::unique("settings-reset-confirm");
    let mut confirm = ctx
        .memory(|m| m.data.get_temp::<ResetConfirmation>(reset_id))
        .unwrap_or_default();
    if tab == SettingsTab::About {
        confirm = ResetConfirmation::Idle;
    }

    egui::Window::new(lang.t("Settings", "设置"))
        .id(egui::Id::unique("dialog-settings"))
        .open(&mut open)
        .resizable(true)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .default_width(520.0)
        .min_width(460.0)
        .show(ctx, |ui| {
            ui.push_id("settings-tab-strip", |ui| {
                ui.horizontal_wrapped(|ui| {
                    for choice in SettingsTab::ALL {
                        ui.push_id(("settings-tab", choice.code()), |ui| {
                            ui.selectable_value(&mut tab, choice, choice.label(lang));
                        });
                    }
                });
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("settings-tab-scroll")
                .max_height(390.0)
                .auto_shrink([false, true])
                .show(ui, |ui| match tab {
                    SettingsTab::General => sections::general(ui, &mut draft, lang, palette),
                    SettingsTab::Scan => sections::scan(ui, &mut draft, lang, palette),
                    SettingsTab::Interface => sections::interface(ui, &mut draft, lang, palette),
                    SettingsTab::About => sections::about(ui, lang, palette),
                });

            ui.add_space(6.0);
            ui.separator();
            // 常显一行即时保存说明；General 页旧的“语言/主题即时生效”
            // 提示已并入这一行，避免两处重复。
            ui.push_id("settings-save-note", |ui| {
                ui.label(
                    RichText::new(lang.t(
                        "All changes are saved immediately. Language and theme take effect at once.",
                        "所有更改即时保存；语言与主题即时生效。",
                    ))
                    .size(10.5)
                    .color(palette.dim),
                );
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if tab != SettingsTab::About {
                    let (label, hint) = match confirm {
                        ResetConfirmation::Idle => (
                            lang.t("Reset defaults", "恢复默认"),
                            lang.t(
                                "Restores every setting to its default.",
                                "将所有设置恢复为默认值。",
                            ),
                        ),
                        ResetConfirmation::Pending => (
                            lang.t("Confirm reset? Click again", "再次点击确认恢复默认"),
                            lang.t("Click again to restore defaults.", "再次点击确认恢复默认。"),
                        ),
                    };
                    let primary = ui
                        .push_id("settings-reset-defaults", |ui| ui.button(label))
                        .inner
                        .on_hover_text(hint)
                        .clicked();
                    let cancel = confirm == ResetConfirmation::Pending
                        && ui
                            .push_id("settings-reset-cancel", |ui| {
                                ui.button(lang.t("Cancel", "取消"))
                            })
                            .inner
                            .clicked();
                    let (next, should_reset) = next_reset_confirmation(confirm, primary, cancel);
                    confirm = next;
                    if should_reset {
                        reset = true;
                        tab = SettingsTab::General;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .push_id("settings-close", |ui| {
                            ui.add_sized(
                                [82.0, 26.0],
                                egui::Button::new(RichText::new(lang.t("Close", "关闭")).strong()),
                            )
                        })
                        .inner
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        });

    if reset {
        draft = Settings::default();
    }
    if draft != app.settings {
        let old = app.settings;
        app.settings = draft;
        app.lang = draft.lang;
        app.theme = draft.theme;
        if draft.default_depth != old.default_depth {
            for view in &mut app.views {
                view.depth_limit = draft.default_depth;
            }
        }
        app.save_settings();
    }
    app.settings_tab = tab.index();
    if close {
        open = false;
    }
    if !open {
        confirm = ResetConfirmation::Idle;
    }
    ctx.memory_mut(|m| {
        if confirm == ResetConfirmation::Idle {
            m.data.remove::<ResetConfirmation>(reset_id);
        } else {
            m.data.insert_temp(reset_id, confirm);
        }
    });
    app.settings_open = open;
}
