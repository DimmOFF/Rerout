//! Dashboard page: live cards for the network interfaces, the rules and the connections.

use crate::{conns, theme};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Margin, Pos2, RichText, Rounding, Sense, Shape, Stroke, Vec2,
};
use rerout_common::adapters::Adapter;
use rerout_common::config::{self, Config};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};
use windows_sys::Win32::NetworkManagement::IpHelper::{GetIfEntry2, MIB_IF_ROW2};

/// samples kept for the graphs (one per second)
const HIST: usize = 60;
const TRACK: Color32 = Color32::from_rgb(29, 42, 71);
const TEXT: Color32 = Color32::from_rgb(230, 236, 247);

struct IfStats {
    last_in: u64,
    last_out: u64,
    last_t: Instant,
    /// bytes per second
    down: f64,
    up: f64,
    hist: VecDeque<f32>,
}

pub struct State {
    last: Option<Instant>,
    stats: HashMap<String, IfStats>,
    conn_hist: VecDeque<f32>,
}

/// Received / sent byte counters of an interface.
fn read_octets(if_index: u32) -> Option<(u64, u64)> {
    unsafe {
        let mut row: MIB_IF_ROW2 = std::mem::zeroed();
        row.InterfaceIndex = if_index;
        if GetIfEntry2(&mut row) != 0 {
            return None;
        }
        Some((row.InOctets, row.OutOctets))
    }
}

impl State {
    pub fn new() -> Self {
        Self {
            last: None,
            stats: HashMap::new(),
            conn_hist: VecDeque::new(),
        }
    }

    /// Sample the interface counters (at most once per second).
    pub fn refresh(&mut self, adapters: &[Adapter], summaries: &HashMap<String, conns::Summary>) {
        if let Some(t) = self.last {
            if t.elapsed() < Duration::from_millis(900) {
                return;
            }
        }
        self.last = Some(Instant::now());

        for a in adapters {
            let Some((rx, tx)) = read_octets(a.if_index) else { continue };
            let now = Instant::now();
            let e = self.stats.entry(a.guid.clone()).or_insert(IfStats {
                last_in: rx,
                last_out: tx,
                last_t: now,
                down: 0.0,
                up: 0.0,
                hist: VecDeque::new(),
            });
            let dt = now.duration_since(e.last_t).as_secs_f64();
            if dt > 0.2 {
                e.down = rx.saturating_sub(e.last_in) as f64 / dt;
                e.up = tx.saturating_sub(e.last_out) as f64 / dt;
                e.last_in = rx;
                e.last_out = tx;
                e.last_t = now;
            }
            e.hist.push_back((e.down + e.up) as f32);
            while e.hist.len() > HIST {
                e.hist.pop_front();
            }
        }

        let total: usize = summaries.values().map(|s| s.allowed + s.denied + s.local).sum();
        self.conn_hist.push_back(total as f32);
        while self.conn_hist.len() > HIST {
            self.conn_hist.pop_front();
        }
    }

    pub fn ui(
        &self,
        ui: &mut egui::Ui,
        cfg: &Config,
        adapters: &[Adapter],
        summaries: &HashMap<String, conns::Summary>,
        rule_procs: usize,
    ) {
        ui.label(RichText::new("Dashboard").strong().size(24.0));
        ui.horizontal(|ui| {
            let host = std::env::var("COMPUTERNAME").unwrap_or_default();
            ui.label(
                RichText::new(format!("{host} \u{b7} {rule_procs} processes under rules"))
                    .small()
                    .color(theme::GRAY),
            );
            ui.label(RichText::new("LIVE").small().color(theme::GREEN));
        });

        // Which interfaces get a card: the ones that are up with an IPv4 address, and those used by a rule
        let routed_to = |a: &Adapter| -> usize {
            cfg.rules
                .iter()
                .filter(|r| r.enabled && r.configured)
                .filter(|r| config::resolve(r, adapters).map(|x| x.guid == a.guid).unwrap_or(false))
                .count()
        };
        let shown: Vec<(&Adapter, usize)> = adapters
            .iter()
            .map(|a| (a, routed_to(a)))
            .filter(|(a, n)| (a.up && !a.ipv4.is_empty()) || *n > 0)
            .collect();

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(8.0);
            let ncol: usize = if ui.available_width() >= 820.0 { 2 } else { 1 };
            let total_cards = shown.len() + 2;
            ui.columns(ncol, |cols| {
                for i in 0..total_cards {
                    let col = &mut cols[i % ncol];
                    if i < shown.len() {
                        self.iface_card(col, shown[i].0, shown[i].1);
                    } else if i == shown.len() {
                        rules_card(col, cfg, adapters);
                    } else {
                        self.conns_card(col, summaries, rule_procs);
                    }
                    col.add_space(14.0);
                }
            });
        });
    }

    /// "Interfaces" page: every adapter with its details and live counters.
    pub fn interfaces_ui(&self, ui: &mut egui::Ui, cfg: &Config, adapters: &[Adapter]) {
        ui.label(RichText::new("Interfaces").strong().size(24.0));
        let up = adapters.iter().filter(|a| a.up).count();
        ui.label(
            RichText::new(format!("{} interfaces \u{b7} {} up", adapters.len(), up))
                .small()
                .color(theme::GRAY),
        );
        ui.add_space(8.0);

        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width() - 2.0);
                egui::Grid::new("interfaces_grid")
                    .striped(true)
                    .num_columns(10)
                    .spacing([18.0, 8.0])
                    .show(ui, |ui| {
                        for h in [
                            "Interface", "Status", "IPv4", "Gateway", "Link", "Down", "Up", "Received", "Sent", "Apps",
                        ] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();

                        for a in adapters {
                            let apps = routed_count(cfg, adapters, a);
                            let (down, upl, rx, tx) = match self.stats.get(&a.guid) {
                                Some(s) => (s.down, s.up, s.last_in, s.last_out),
                                None => (0.0, 0.0, 0, 0),
                            };
                            ui.vertical(|ui| {
                                ui.add(
                                    egui::Label::new(RichText::new(&a.name).strong())
                                        .wrap_mode(egui::TextWrapMode::Extend),
                                );
                                ui.label(RichText::new(a.kind()).small().color(theme::GRAY));
                            });
                            if a.up {
                                theme::chip(ui, "Up", theme::GREEN);
                            } else {
                                theme::chip(ui, "Down", theme::GRAY);
                            }
                            let v6 = if a.ipv6.is_empty() { "no IPv6 address".to_string() } else { a.ipv6.join("\n") };
                            ui.label(dash_if_empty(a.ipv4.join(", "))).on_hover_text(v6);
                            ui.label(a.gateway.clone().unwrap_or_else(|| "-".into()));
                            ui.label(fmt_speed(a.link_speed));
                            let (d, du) = fmt_rate(down);
                            ui.label(format!("{d} {du}"));
                            let (u, uu) = fmt_rate(upl);
                            ui.label(format!("{u} {uu}"));
                            ui.label(fmt_bytes(rx));
                            ui.label(fmt_bytes(tx));
                            ui.label(apps.to_string());
                            ui.end_row();
                        }
                    });
            });
        });
    }

    fn iface_card(&self, ui: &mut egui::Ui, a: &Adapter, apps: usize) {
        let empty: VecDeque<f32> = VecDeque::new();
        let (down, up, hist) = match self.stats.get(&a.guid) {
            Some(s) => (s.down, s.up, &s.hist),
            None => (0.0, 0.0, &empty),
        };
        let total = down + up;
        let cap = link_bytes(a.link_speed);
        let frac = if cap > 0.0 {
            (total / cap).sqrt() as f32
        } else {
            (total / 1.0e7).min(1.0).sqrt() as f32
        };
        let (big, unit) = fmt_rate(total);
        let pill = if !a.up {
            ("Down".to_string(), theme::GRAY)
        } else if apps > 0 {
            (format!("{apps} app(s)"), theme::ACCENT)
        } else {
            ("Up".to_string(), theme::GREEN)
        };
        card(
            ui,
            &format!("{} \u{b7} {}", a.name, a.kind()),
            Some(pill),
            |ui| {
                ui.horizontal(|ui| {
                    ring(ui, 108.0, frac, theme::ACCENT, &big, unit);
                    ui.add_space(14.0);
                    let w = ui.available_width();
                    spark(ui, egui::vec2(w, 96.0), hist, theme::ACCENT);
                });
            },
            [
                ("Address", a.ipv4.first().cloned().unwrap_or_else(|| "-".into()), None),
                ("Gateway", a.gateway.clone().unwrap_or_else(|| "-".into()), None),
                ("Link", fmt_speed(a.link_speed), None),
                ("Apps via it", apps.to_string(), None),
            ],
        );
    }

    fn conns_card(&self, ui: &mut egui::Ui, summaries: &HashMap<String, conns::Summary>, rule_procs: usize) {
        let (mut allowed, mut denied, mut local) = (0usize, 0usize, 0usize);
        for s in summaries.values() {
            allowed += s.allowed;
            denied += s.denied;
            local += s.local;
        }
        let total = allowed + denied + local;
        let color = if denied > 0 { theme::ORANGE } else { theme::GREEN };
        let frac = if total == 0 { 0.0 } else { denied as f32 / total as f32 };
        let pill = if denied > 0 {
            (format!("{denied} not allowed"), theme::ORANGE)
        } else {
            ("all allowed".to_string(), theme::GREEN)
        };
        let hist = &self.conn_hist;
        card(
            ui,
            "Connections",
            Some(pill),
            |ui| {
                ui.horizontal(|ui| {
                    ring(ui, 108.0, frac, color, &total.to_string(), "live");
                    ui.add_space(14.0);
                    let w = ui.available_width();
                    spark(ui, egui::vec2(w, 96.0), hist, color);
                });
            },
            [
                ("Allowed", allowed.to_string(), None),
                ("Not allowed", denied.to_string(), if denied > 0 { Some(theme::ORANGE) } else { None }),
                ("Loopback", local.to_string(), None),
                ("Processes", rule_procs.to_string(), None),
            ],
        );
    }
}

fn rules_card(ui: &mut egui::Ui, cfg: &Config, adapters: &[Adapter]) {
    let total = cfg.rules.len();
    let active = cfg.rules.iter().filter(|r| r.enabled && r.configured).count();
    let unconfigured = cfg.rules.iter().filter(|r| !r.configured).count();
    let disabled = cfg.rules.iter().filter(|r| r.configured && !r.enabled).count();
    let frac = if total == 0 { 0.0 } else { active as f32 / total as f32 };
    let pill = (
        format!("{active} active"),
        if active > 0 { theme::GREEN } else { theme::GRAY },
    );
    card(
        ui,
        "Rules",
        Some(pill),
        |ui| {
            ui.horizontal(|ui| {
                ring(ui, 108.0, frac, theme::GREEN, &format!("{active}/{total}"), "controlled");
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    if total == 0 {
                        ui.label(RichText::new("No applications yet").color(theme::GRAY));
                    }
                    for r in cfg.rules.iter().filter(|r| r.configured).take(4) {
                        let name = std::path::Path::new(&r.exe_path)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| r.exe_path.clone());
                        let via = match config::resolve(r, adapters) {
                            Some(a) => a.name.clone(),
                            None => "blocked".to_string(),
                        };
                        ui.horizontal(|ui| {
                            ui.label(name);
                            ui.label(RichText::new(format!("via {via}")).small().color(theme::GRAY));
                        });
                    }
                });
            });
        },
        [
            ("Applications", total.to_string(), None),
            ("Groups", cfg.groups.len().to_string(), None),
            (
                "Not configured",
                unconfigured.to_string(),
                if unconfigured > 0 { Some(theme::ORANGE) } else { None },
            ),
            ("Disabled", disabled.to_string(), None),
        ],
    );
}

// ----------------------------------------------------------------------------------------
// Drawing helpers
// ----------------------------------------------------------------------------------------

/// Dashboard card: header (title + status pill), body, and a strip with four values.
fn card(
    ui: &mut egui::Ui,
    title: &str,
    pill: Option<(String, Color32)>,
    body: impl FnOnce(&mut egui::Ui),
    stats: [(&str, String, Option<Color32>); 4],
) {
    egui::Frame::none()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0_f32, theme::CARD_STROKE))
        .rounding(14.0)
        .show(ui, |ui| {
            // minus the frame stroke, see list.rs
            ui.set_width(ui.available_width() - 2.0);
            ui.spacing_mut().item_spacing.y = 0.0;

            egui::Frame::none().inner_margin(Margin::symmetric(16.0, 12.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).strong().size(15.0));
                    if let Some((text, color)) = pill {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::chip(ui, text, color);
                        });
                    }
                });
            });

            egui::Frame::none().inner_margin(Margin::symmetric(16.0, 4.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(124.0);
                body(ui);
            });

            egui::Frame::none()
                .fill(theme::WELL)
                .rounding(Rounding { nw: 0.0, ne: 0.0, sw: 14.0, se: 14.0 })
                .inner_margin(Margin::symmetric(16.0, 10.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.columns(4, |cols| {
                        for (i, (label, value, color)) in stats.iter().enumerate() {
                            cols[i].label(RichText::new(*label).small().color(theme::GRAY));
                            let mut text = RichText::new(value.as_str()).strong();
                            if let Some(c) = color {
                                text = text.color(*c);
                            }
                            cols[i].label(text);
                        }
                    });
                });
        });
}

/// Ring gauge: track + value arc, big text and a small caption in the middle.
fn ring(ui: &mut egui::Ui, size: f32, frac: f32, color: Color32, big: &str, small: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let c = rect.center();
    let r = size * 0.5 - 8.0;
    let p = ui.painter();
    p.circle_stroke(c, r, Stroke::new(9.0_f32, TRACK));

    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.004 {
        let steps = ((frac * 64.0).ceil() as usize).max(2);
        let start = -std::f32::consts::FRAC_PI_2;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = start + frac * std::f32::consts::TAU * (i as f32 / steps as f32);
                egui::pos2(c.x + r * a.cos(), c.y + r * a.sin())
            })
            .collect();
        let (first, last) = (pts[0], pts[pts.len() - 1]);
        p.add(Shape::line(pts, Stroke::new(9.0_f32, color)));
        // round caps
        p.circle_filled(first, 4.5, color);
        p.circle_filled(last, 4.5, color);
    }
    p.text(c + egui::vec2(0.0, -3.0), Align2::CENTER_CENTER, big, FontId::proportional(22.0), TEXT);
    p.text(c + egui::vec2(0.0, 15.0), Align2::CENTER_CENTER, small, FontId::proportional(11.0), theme::GRAY);
}

/// Line graph with a soft area below it. The newest sample is on the right.
fn spark(ui: &mut egui::Ui, size: Vec2, vals: &VecDeque<f32>, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    if vals.len() < 2 {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "collecting data...",
            FontId::proportional(11.0),
            theme::GRAY,
        );
        return;
    }
    let max = vals.iter().cloned().fold(1.0_f32, f32::max);
    let n = vals.len();
    let dx = rect.width() / (HIST as f32 - 1.0);
    let pts: Vec<Pos2> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.right() - (n - 1 - i) as f32 * dx;
            let y = rect.bottom() - 4.0 - (v / max) * (rect.height() - 12.0);
            egui::pos2(x, y)
        })
        .collect();
    for pt in &pts {
        p.line_segment(
            [egui::pos2(pt.x, rect.bottom()), *pt],
            Stroke::new(dx.max(1.0), color.gamma_multiply(0.14)),
        );
    }
    p.add(Shape::line(pts, Stroke::new(2.0_f32, color)));
}

/// Link capacity in bytes per second (0 = unknown).
fn link_bytes(bits: u64) -> f64 {
    if bits == 0 || bits == u64::MAX {
        0.0
    } else {
        bits as f64 / 8.0
    }
}

fn fmt_rate(bytes_per_s: f64) -> (String, &'static str) {
    if bytes_per_s >= 1_048_576.0 {
        (format!("{:.1}", bytes_per_s / 1_048_576.0), "MB/s")
    } else if bytes_per_s >= 1024.0 {
        (format!("{:.0}", bytes_per_s / 1024.0), "KB/s")
    } else {
        (format!("{:.0}", bytes_per_s), "B/s")
    }
}

fn fmt_speed(bits: u64) -> String {
    if bits == 0 || bits == u64::MAX {
        "-".to_string()
    } else if bits >= 1_000_000_000 {
        format!("{} Gbps", bits as f64 / 1e9)
    } else if bits >= 1_000_000 {
        format!("{} Mbps", bits / 1_000_000)
    } else {
        format!("{} Kbps", bits / 1_000)
    }
}

/// How many enabled, configured rules send their traffic through this interface right now.
fn routed_count(cfg: &Config, adapters: &[Adapter], a: &Adapter) -> usize {
    cfg.rules
        .iter()
        .filter(|r| r.enabled && r.configured)
        .filter(|r| config::resolve(r, adapters).map(|x| x.guid == a.guid).unwrap_or(false))
        .count()
}

fn dash_if_empty(s: String) -> String {
    if s.is_empty() {
        "-".to_string()
    } else {
        s
    }
}

fn fmt_bytes(b: u64) -> String {
    let b = b as f64;
    if b >= 1_073_741_824.0 {
        format!("{:.1} GB", b / 1_073_741_824.0)
    } else if b >= 1_048_576.0 {
        format!("{:.1} MB", b / 1_048_576.0)
    } else if b >= 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{b:.0} B")
    }
}
