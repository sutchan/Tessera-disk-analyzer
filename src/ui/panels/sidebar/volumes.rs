use eframe::egui::{self, RichText, Sense, Stroke};

use tessera::format::human_size;

use super::{SidebarActions, SidebarData};

/// What a click on a volume row should do.
///
/// Single click only selects the volume; a double click scans it. Keeping this
/// a pure function makes the rule easy to test and keeps the sidebar aligned
/// with the toolbar chip and the docs.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum VolumeIntent {
    Select(usize),
    Scan(usize),
    None,
}

pub(super) fn volume_intent(clicked: bool, double_clicked: bool, index: usize) -> VolumeIntent {
    // A double click also reports `clicked()` on the same frame; check it first
    // so a double click never degrades into "select only".
    if double_clicked {
        VolumeIntent::Scan(index)
    } else if clicked {
        VolumeIntent::Select(index)
    } else {
        VolumeIntent::None
    }
}

pub(super) fn show(ui: &mut egui::Ui, data: &SidebarData, actions: &mut SidebarActions) {
    let palette = data.palette;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(data.lang.t("Volumes", "磁盘卷"))
                .strong()
                .size(13.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .push_id("sidebar-volumes-refresh", |ui| {
                    ui.small_button(data.lang.t("Refresh", "刷新"))
                })
                .inner
                .clicked()
            {
                actions.refresh = true;
            }
        });
    });
    ui.add_space(2.0);

    for (index, disk) in data.disks.iter().enumerate() {
        let current = data.current_volume == Some(index);
        let selected = data.selected_volume == Some(index);
        ui.horizontal(|ui| {
            let name = format!(
                "{}{}{}",
                if current { "● " } else { "" },
                disk.mount_label(),
                if disk.label == disk.mount_label() {
                    String::new()
                } else {
                    format!("  {}", disk.label)
                }
            );
            let text = if current {
                RichText::new(name)
                    .strong()
                    .size(12.0)
                    .color(palette.accent)
            } else {
                RichText::new(name).strong().size(12.0)
            };
            // Keep the button frameless so rows never change height; the
            // selected row gets an accent outline painted on top instead. The
            // current (scanned) volume keeps the `●` marker so the two states
            // stay distinct.
            let response = ui
                .push_id(("sidebar-volume", &disk.mount), |ui| {
                    ui.add(egui::Button::new(text).frame(false))
                })
                .inner
                .on_hover_text(format!(
                    "{}\n{} {} · {}{}",
                    data.lang.t(
                        "Click: select · Double-click: scan",
                        "单击：选中 · 双击：扫描"
                    ),
                    data.lang.t("Scan", "扫描"),
                    disk.mount.display(),
                    disk.kind,
                    if disk.removable {
                        data.lang.t(" · removable", " · 可移动")
                    } else {
                        ""
                    }
                ));
            if selected {
                ui.painter().rect_stroke(
                    response.rect,
                    4.0,
                    Stroke::new(1.0, palette.accent),
                    egui::StrokeKind::Inside,
                );
            }
            match volume_intent(response.clicked(), response.double_clicked(), index) {
                VolumeIntent::Select(target) => actions.select_volume = Some(target),
                VolumeIntent::Scan(target) => {
                    actions.select_volume = Some(target);
                    actions.scan_request = Some(disk.mount.clone());
                }
                VolumeIntent::None => {}
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(human_size(disk.free))
                        .size(10.0)
                        .color(palette.dim),
                )
                .on_hover_text(format!(
                    "{} {}",
                    human_size(disk.free),
                    data.lang.t("free", "可用")
                ));
            });
        });

        // One thin capacity line instead of a full progress bar keeps the
        // volume list short, leaving room for scan stats and tags below.
        let fraction = disk.used_fraction().clamp(0.0, 1.0);
        let width = ui.available_width();
        let (track, response) = ui.allocate_exact_size(egui::vec2(width, 3.0), Sense::hover());
        ui.painter().rect_filled(track, 1.5, palette.border);
        let fill =
            egui::Rect::from_min_size(track.min, egui::vec2(width * fraction, track.height()));
        if fraction > 0.0 {
            ui.painter().rect_filled(
                fill,
                1.5,
                if fraction >= 0.9 {
                    palette.error
                } else {
                    palette.accent
                },
            );
        }
        response.on_hover_text(format!(
            "{} / {} · {} {}",
            human_size(disk.used()),
            human_size(disk.total),
            human_size(disk.free),
            data.lang.t("free", "可用")
        ));
        ui.add_space(5.0);
    }

    ui.add_space(3.0);
    ui.horizontal(|ui| {
        if ui
            .push_id("sidebar-home-folder", |ui| {
                ui.small_button(data.lang.t("Home folder", "主目录"))
            })
            .inner
            .clicked()
        {
            actions.scan_request = Some(crate::app::home_dir());
        }
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
}

#[cfg(test)]
mod tests {
    use super::{volume_intent, VolumeIntent};

    #[test]
    fn single_click_selects_without_scanning() {
        assert_eq!(volume_intent(true, false, 2), VolumeIntent::Select(2));
    }

    #[test]
    fn double_click_scans() {
        assert_eq!(volume_intent(false, true, 2), VolumeIntent::Scan(2));
    }

    #[test]
    fn double_click_wins_over_single_click_on_same_frame() {
        // egui reports `clicked()` on the second click as well; scanning must
        // win so a double click never degrades into "select only".
        assert_eq!(volume_intent(true, true, 1), VolumeIntent::Scan(1));
    }

    #[test]
    fn no_click_does_nothing() {
        assert_eq!(volume_intent(false, false, 0), VolumeIntent::None);
    }
}
