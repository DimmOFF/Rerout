//! "Connections" page: the sockets of all applications in the list at once.

use crate::conns::{ConnAction, ConnRow, Verdict};
use crate::theme;
use eframe::egui::{self, RichText};
use std::collections::HashSet;

pub struct State {
    pub search: String,
    pub only_denied: bool,
    pub hide_local: bool,
    /// result of the last close action
    pub msg: String,
}

impl State {
    pub fn new() -> Self {
        Self {
            search: String::new(),
            only_denied: false,
            hide_local: true,
            msg: String::new(),
        }
    }
}

pub fn ui(state: &mut State, ui: &mut egui::Ui, rows: &[ConnRow], elevated: bool) -> ConnAction {
    let mut action = ConnAction::None;

    ui.label(RichText::new("Connections").strong().size(24.0));
    let apps: HashSet<&str> = rows.iter().map(|r| r.app.as_str()).collect();
    ui.label(
        RichText::new(format!("{} sockets \u{b7} {} applications", rows.len(), apps.len()))
            .small()
            .color(theme::GRAY),
    );
    ui.add_space(6.0);

    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.search)
                .hint_text("Search application, process or address...")
                .desired_width(300.0),
        );
        ui.checkbox(&mut state.only_denied, "Only not allowed");
        ui.checkbox(&mut state.hide_local, "Hide LISTEN and loopback");
    });

    let closable_bad = rows
        .iter()
        .filter(|r| r.verdict == Verdict::Denied && r.target.is_some())
        .count();
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                closable_bad > 0,
                egui::Button::new(format!("Close not-allowed connections ({closable_bad})")),
            )
            .on_hover_text("Reset every connection that is on a not-allowed interface; the app reconnects using the current rule")
            .clicked()
        {
            action = ConnAction::CloseDenied;
        }
        if !elevated {
            ui.label(
                RichText::new("Closing connections needs administrator rights.")
                    .small()
                    .color(theme::ORANGE),
            );
            if ui.button("Restart as administrator").clicked() {
                action = ConnAction::Elevate;
            }
        }
    });
    if !state.msg.is_empty() {
        ui.label(RichText::new(&state.msg).small());
    }
    ui.separator();

    let q = state.search.to_lowercase();
    let visible: Vec<&ConnRow> = rows
        .iter()
        .filter(|r| {
            if state.hide_local && r.hideable {
                return false;
            }
            if state.only_denied && r.verdict != Verdict::Denied {
                return false;
            }
            q.is_empty()
                || [&r.app, &r.proc, &r.local, &r.remote, &r.iface]
                    .iter()
                    .any(|s| s.to_lowercase().contains(&q))
        })
        .collect();

    if visible.is_empty() {
        ui.label(RichText::new("No matching connections (applications that are not running have none)").color(theme::GRAY));
        return action;
    }

    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        egui::Grid::new("all_conn_grid")
            .striped(true)
            .num_columns(9)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                for h in [
                    "Application", "Process", "Proto", "Local address", "Remote address", "State", "Interface", "Rule", "",
                ] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();

                for r in visible {
                    let (text, color) = match r.verdict {
                        Verdict::Allowed => ("allowed", theme::GREEN),
                        Verdict::Denied => ("NOT allowed", theme::ORANGE),
                        Verdict::Unbound => ("not determined", theme::GRAY),
                        Verdict::Local => ("local", theme::GRAY),
                    };
                    ui.label(RichText::new(&r.app).strong());
                    ui.label(&r.proc);
                    ui.label(r.proto);
                    ui.label(&r.local);
                    ui.label(&r.remote);
                    ui.label(&r.state);
                    ui.label(&r.iface);
                    ui.label(RichText::new(text).color(color));
                    match r.target {
                        Some(t) => {
                            if ui
                                .small_button("Close")
                                .on_hover_text("Reset this connection; the app reconnects using the current rule")
                                .clicked()
                            {
                                action = ConnAction::Close(t);
                            }
                        }
                        None => {
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
    });
    action
}
