//! "Settings" page: autostart, administrator rights, files, about.

use crate::diag::Diag;
use crate::{autostart, elevate, theme, tray, version};
use eframe::egui::{self, RichText};

pub struct State {
    autostart: bool,
    msg: String,
}

impl State {
    pub fn new() -> Self {
        Self {
            autostart: autostart::is_enabled(),
            msg: String::new(),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, elevated: bool, d: &Diag) {
        ui.label(RichText::new("Settings").strong().size(24.0));
        ui.add_space(8.0);

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            theme::section(ui, "General", |ui| {
                let mut on = self.autostart;
                if ui
                    .checkbox(&mut on, "Start Rerout with Windows (minimized to the tray)")
                    .changed()
                {
                    if !autostart::set(on) {
                        self.msg = "Could not change the autostart setting".into();
                    }
                    self.autostart = autostart::is_enabled();
                }
                ui.label(
                    RichText::new("Closing the window minimizes Rerout to the tray. Use the tray menu to quit.")
                        .small()
                        .color(theme::GRAY),
                );
            });

            theme::section(ui, "Administrator rights", |ui| {
                if elevated {
                    ui.label(RichText::new("Running as administrator").color(theme::GREEN));
                } else {
                    ui.label(RichText::new("Running without administrator rights").color(theme::ORANGE));
                    ui.label(
                        RichText::new(
                            "Closing TCP connections and controlling applications that run as administrator need them.",
                        )
                        .small()
                        .color(theme::GRAY),
                    );
                    if ui.button("Restart as administrator").clicked() {
                        if elevate::restart_as_admin() {
                            tray::quit(); // the new, elevated instance takes over
                        }
                        self.msg = "The administrator restart was cancelled".into();
                    }
                }
            });

            let path = rerout_common::config::config_path();
            theme::section(ui, "Files", |ui| {
                ui.label(RichText::new(path.display().to_string()).monospace().small());
                ui.horizontal(|ui| {
                    if ui.button("Open folder").clicked() {
                        if let Some(dir) = path.parent() {
                            let _ = std::process::Command::new("explorer").arg(dir).spawn();
                        }
                    }
                    if ui.button("Copy path").clicked() {
                        ui.output_mut(|o| o.copied_text = path.display().to_string());
                    }
                });
            });

            theme::section(ui, "Performance", |ui| {
                ui.label(format!(
                    "UI frames: {:.1} per second (average {:.1} ms, longest {:.1} ms)",
                    d.fps, d.avg_ms, d.max_ms
                ));
                ui.label(format!(
                    "CPU (100% = one core): UI thread {:.1}%, watcher {:.1}%, other threads {:.1}%",
                    d.cpu_main, d.cpu_watcher, d.cpu_other
                ));
                if let Some((tid, pct)) = d.busiest_other {
                    ui.label(
                        RichText::new(format!("Busiest other thread: #{tid} ({pct:.1}%)"))
                            .small()
                            .color(theme::GRAY),
                    );
                }
                ui.label(
                    RichText::new(format!(
                        "Last refreshes: summaries {:.1} ms, connections {:.1} ms",
                        d.summaries_ms, d.conns_ms
                    ))
                    .small()
                    .color(theme::GRAY),
                );
                ui.label(
                    RichText::new(
                        "At rest the UI should draw about one frame per second, and none while the window is \
                         hidden in the tray. Numbers refresh every 5 seconds while a frame is drawn.",
                    )
                    .small()
                    .color(theme::GRAY),
                );
            });

            theme::section(ui, "About", |ui| {
                ui.label(format!("Rerout {}", version::VERSION));
                ui.label(RichText::new(format!("Built: {}", version::BUILD_DATE)).small().color(theme::GRAY));
                if !version::GIT.is_empty() {
                    ui.label(RichText::new(format!("Commit: {}", version::GIT)).small().color(theme::GRAY));
                }
                ui.label(
                    RichText::new(format!(
                        "Settings format version: {}",
                        rerout_common::config::CONFIG_VERSION
                    ))
                    .small()
                    .color(theme::GRAY),
                );
            });

            if !self.msg.is_empty() {
                ui.label(RichText::new(&self.msg).small());
            }
        });
    }
}
