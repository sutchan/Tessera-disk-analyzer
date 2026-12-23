use super::*;

use eframe::egui::{self, RichText, Stroke};

use tessera::format::{human_count, human_duration, human_size};
use tessera::i18n::Lang;

use crate::ui::panels;
use crate::ui::panes;
use crate::ui::text::fit;

impl App {
    pub(crate) fn draw_center(&mut self, ui: &mut egui::Ui) {
        let visible = self.layout.count().min(self.views.len());
        for index in 0..visible {
            self.ensure_filtered(index);
        }
        let palette = self.palette;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.panel).inner_margin(8.0))
            .show(ui, |ui| {
                panels::breadcrumbs(self, ui);
                ui.add_space(3.0);
                panels::filter_bar(self, ui);
                ui.add_space(5.0);

                if self.tree.is_none() {
                    self.empty_state(ui);
                    return;
                }
                panes::show(self, ui);
            });
    }

    pub(crate) fn empty_state(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;
        let height = ui.available_height();
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), height),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                ui.add_space((height * 0.16).max(12.0));
                ui.label(
                    RichText::new(
                        self.lang
                            .t("See what is using your disk", "看清磁盘空间被什么占用"),
                    )
                    .size(25.0)
                    .strong()
                    .color(palette.accent),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(self.lang.t(
                        "Drop a folder anywhere in this window, or start from a volume.",
                        "把文件夹拖进窗口，或直接从磁盘卷开始。",
                    ))
                    .size(13.0)
                    .color(palette.dim),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() / 2.0 - 150.0).max(0.0));
                    if ui
                        .push_id("empty-scan-home", |ui| {
                            ui.button(self.lang.t("Scan home folder", "扫描主目录"))
                        })
                        .inner
                        .clicked()
                    {
                        self.path_input = home_dir().display().to_string();
                        self.request_scan(home_dir());
                    }
                    if ui
                        .push_id("empty-choose-folder", |ui| {
                            ui.button(self.lang.t("Choose folder…", "选择文件夹…"))
                        })
                        .inner
                        .clicked()
                    {
                        self.open_picker();
                    }
                });
                ui.add_space(26.0);
                ui.label(
                    RichText::new(self.lang.t(
                        "Everything stays local: one scan, one window, no indexing service.",
                        "全部在本地完成：一次扫描、一个窗口，没有后台索引服务。",
                    ))
                    .size(11.5)
                    .color(palette.dim),
                );
            },
        );
    }

    pub(crate) fn draw_overlays(&mut self, ctx: &egui::Context) {
        if self.scanner.is_none() {
            return;
        }
        self.draw_scan_progress(ctx);
    }

    pub(crate) fn draw_scan_progress(&mut self, ctx: &egui::Context) {
        let palette = self.palette;
        let progress = self.progress.clone();
        // `scan-progress-overlay` 说明这是扫描进度浮层（区别于工具栏/对话框），
        // 与内部 `scan-progress-overlay-stop` 控件 ID 同域，稳定且语义明确。
        egui::Area::new(egui::Id::unique("scan-progress-overlay"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -42.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(8)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(330.0);
                        ui.horizontal(|ui| {
                            if self.reduced_motion {
                                // Static indicator: no spinning animation (WCAG 2.3.3).
                                ui.push_id("scan-progress-static-dot", |ui| {
                                    ui.label(RichText::new("●").color(palette.accent));
                                });
                            } else {
                                ui.spinner();
                            }
                            ui.label(RichText::new(self.lang.t("Scanning", "正在扫描")).strong());
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .push_id("scan-progress-overlay-stop", |ui| {
                                            ui.button(self.lang.t("Stop", "停止"))
                                        })
                                        .inner
                                        .clicked()
                                    {
                                        self.stop_scan();
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        // 扫描总量未知，只展示动画条，避免恒为 0% 的误导百分比；
                        // 减弱动态效果偏好下改为静止条。
                        let mut bar = egui::ProgressBar::new(0.0).desired_width(310.0);
                        if !self.reduced_motion {
                            bar = bar.animate(true);
                        }
                        ui.add(bar);
                        ui.add_space(4.0);
                        let stats = match self.lang {
                            Lang::En => format!(
                                "{}  ·  {} files  ·  {} folders  ·  {}",
                                human_size(progress.bytes),
                                human_count(progress.files),
                                human_count(progress.dirs),
                                human_duration(progress.elapsed.as_millis() as u64)
                            ),
                            Lang::ZhCn => format!(
                                "{}  ·  {} 个文件  ·  {} 个文件夹  ·  {}",
                                human_size(progress.bytes),
                                human_count(progress.files),
                                human_count(progress.dirs),
                                human_duration(progress.elapsed.as_millis() as u64)
                            ),
                        };
                        ui.label(RichText::new(stats).small().color(palette.dim));
                        if !progress.current_dir.is_empty() {
                            ui.label(
                                RichText::new(fit(&progress.current_dir, 310.0, 10.5))
                                    .small()
                                    .color(palette.dim),
                            );
                        }
                    });
            });
    }
}
