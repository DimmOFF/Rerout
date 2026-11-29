//! Left navigation panel (sidebar) in the dashboard style, with drawn vector icons.

use crate::theme;
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, RichText, Sense, Stroke};

/// Pages of the application. Only the ones that exist are listed here.
#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Dashboard,
    Applications,
    Connections,
    Interfaces,
    Settings,
}

#[derive(Clone, Copy)]
enum Icon {
    Dashboard,
    Applications,
    Connections,
    Interfaces,
    Settings,
}

type Entry = (&'static str, Option<Page>, Icon);

/// (section, entries). A page of `None` is not there yet: shown dimmed with "soon".
const ITEMS: [(&str, &[Entry]); 3] = [
    (
        "MAIN",
        &[
            ("Dashboard", Some(Page::Dashboard), Icon::Dashboard),
            ("Applications", Some(Page::Applications), Icon::Applications),
            ("Connections", Some(Page::Connections), Icon::Connections),
        ],
    ),
    ("NETWORK", &[("Interfaces", Some(Page::Interfaces), Icon::Interfaces)]),
    ("APP", &[("Settings", Some(Page::Settings), Icon::Settings)]),
];

pub struct Nav {
    logo: egui::TextureHandle,
}

impl Nav {
    pub fn new(ctx: &egui::Context) -> Self {
        let img = egui::ColorImage::from_rgba_unmultiplied([56, 56], &crate::logo::icon_rgba(56));
        let logo = ctx.load_texture("rerout-logo", img, egui::TextureOptions::LINEAR);
        Self { logo }
    }

    /// Draw the sidebar. Returns the page the user clicked.
    pub fn ui(&self, ui: &mut egui::Ui, current: Page) -> Option<Page> {
        let mut go = None;
        ui.spacing_mut().item_spacing.y = 3.0;

        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.add(egui::Image::new(egui::load::SizedTexture::new(
                self.logo.id(),
                egui::vec2(28.0, 28.0),
            )));
            ui.label(RichText::new("Rerout").strong().size(18.0));
            ui.label(RichText::new(format!("v{}", crate::version::VERSION)).small().color(theme::GRAY))
                .on_hover_text(crate::version::about());
        });
        ui.add_space(6.0);

        for (section, items) in ITEMS.iter() {
            ui.add_space(12.0);
            ui.label(RichText::new(*section).small().color(theme::GRAY));
            ui.add_space(2.0);
            for (label, page, icon) in items.iter() {
                let active = *page == Some(current);
                if item(ui, label, *icon, active, page.is_some()).clicked() {
                    if let Some(p) = page {
                        go = Some(*p);
                    }
                }
            }
        }
        go
    }
}

/// One entry of the sidebar: icon + label, highlighted when active.
fn item(ui: &mut egui::Ui, label: &str, icon: Icon, active: bool, enabled: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), sense);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if active {
            painter.rect_filled(rect, 9.0, theme::NAV_ACTIVE);
        } else if enabled && resp.hovered() {
            painter.rect_filled(rect, 9.0, theme::NAV_HOVER);
        }
        let fg = if active {
            Color32::WHITE
        } else if enabled {
            theme::NAV_TEXT
        } else {
            theme::GRAY.gamma_multiply(0.55)
        };
        draw_icon(painter, icon, egui::pos2(rect.left() + 21.0, rect.center().y), fg);
        painter.text(
            egui::pos2(rect.left() + 40.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.0),
            fg,
        );
        if !enabled {
            painter.text(
                egui::pos2(rect.right() - 10.0, rect.center().y),
                Align2::RIGHT_CENTER,
                "soon",
                FontId::proportional(11.0),
                fg,
            );
        }
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp.on_hover_text("Coming in an upcoming update")
    }
}

/// Simple outline icons (about 16x16) drawn with the painter.
fn draw_icon(p: &Painter, icon: Icon, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5_f32, col);
    match icon {
        // four tiles
        Icon::Dashboard => {
            for (dx, dy) in [(-4.5_f32, -4.5_f32), (4.5, -4.5), (-4.5, 4.5), (4.5, 4.5)] {
                p.rect_stroke(
                    Rect::from_center_size(egui::pos2(c.x + dx, c.y + dy), egui::vec2(6.5, 6.5)),
                    1.5,
                    s,
                );
            }
        }
        // application window with a title bar
        Icon::Applications => {
            let r = Rect::from_center_size(c, egui::vec2(15.0, 12.0));
            p.rect_stroke(r, 2.5, s);
            p.line_segment(
                [egui::pos2(r.left(), r.top() + 4.0), egui::pos2(r.right(), r.top() + 4.0)],
                s,
            );
        }
        // two nodes and a link
        Icon::Connections => {
            p.circle_stroke(egui::pos2(c.x - 5.5, c.y), 3.0, s);
            p.circle_stroke(egui::pos2(c.x + 5.5, c.y), 3.0, s);
            p.line_segment([egui::pos2(c.x - 2.5, c.y), egui::pos2(c.x + 2.5, c.y)], s);
        }
        // network topology: one node on top, two below
        Icon::Interfaces => {
            p.circle_stroke(egui::pos2(c.x, c.y - 4.5), 2.6, s);
            p.circle_stroke(egui::pos2(c.x - 5.0, c.y + 4.5), 2.6, s);
            p.circle_stroke(egui::pos2(c.x + 5.0, c.y + 4.5), 2.6, s);
            p.line_segment([egui::pos2(c.x, c.y - 2.0), egui::pos2(c.x - 4.0, c.y + 2.0)], s);
            p.line_segment([egui::pos2(c.x, c.y - 2.0), egui::pos2(c.x + 4.0, c.y + 2.0)], s);
        }
        // gear: a ring with teeth
        Icon::Settings => {
            p.circle_stroke(c, 3.0, s);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                p.line_segment(
                    [
                        egui::pos2(c.x + 5.0 * a.cos(), c.y + 5.0 * a.sin()),
                        egui::pos2(c.x + 7.2 * a.cos(), c.y + 7.2 * a.sin()),
                    ],
                    s,
                );
            }
        }
    }
}
