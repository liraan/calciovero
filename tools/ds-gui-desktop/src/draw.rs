//! Pure drawing helpers extracted from `GuiApp` (D1-1 step 1).
//! These take no `self` and depend only on their arguments plus `Palette`.
use crate::gui::{Palette, Player, Sheet, p2, rgb, v2};
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Shape, Vec2};

/// Draws the three diagonal corner strokes of a window resize handle.
pub(crate) fn resize_handle(ui: &egui::Ui, rect: Rect, pal: Palette) {
    let max = rect.max;
    let p = ui.painter();
    let s = egui::Stroke::new(1.5_f32, pal.muted);
    for o in [0.0, 5.0, 10.0] {
        p.line_segment(
            [
                p2(max.x - 16.0 + o, max.y - 4.0),
                p2(max.x - 4.0, max.y - 16.0 + o),
            ],
            s,
        );
    }
}

/// Returns an [`egui::Frame`] with the standard window fill, shadow, and margins.
pub(crate) fn window_frame(pal: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(pal.solid)
        .corner_radius(CornerRadius::same(14))
        .stroke(egui::Stroke::new(1.0_f32, pal.line))
        .shadow(egui::epaint::Shadow {
            offset: [0, 18],
            blur: 45,
            spread: 0,
            color: Color32::from_black_alpha(110),
        })
        .inner_margin(12.0)
}

/// Draws a sheet icon from its line geometry, centered in `r`.
pub(crate) fn draw_icon(ui: &egui::Ui, r: Rect, sheet: Sheet, color: Color32) {
    let p = ui.painter();
    let s = egui::Stroke::new(1.6_f32, color);
    let c = r.center();
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([p2(c.x + a.0, c.y + a.1), p2(c.x + b.0, c.y + b.1)], s)
    };
    match sheet {
        Sheet::Giornata => {
            line((-9., -7.), (9., -7.));
            line((-9., -7.), (-9., 8.));
            line((9., -7.), (9., 8.));
            line((-9., 8.), (9., 8.));
            line((-9., -2.), (9., -2.));
            line((-5., -10.), (-5., -4.));
            line((5., -10.), (5., -4.));
        }
        Sheet::Posta => {
            line((-9., -6.), (9., -6.));
            line((-9., -6.), (-9., 7.));
            line((9., -6.), (9., 7.));
            line((-9., 7.), (9., 7.));
            line((-9., -6.), (0., 1.));
            line((9., -6.), (0., 1.));
        }
        Sheet::Allenamento => {
            line((-9., 0.), (9., 0.));
            line((-9., -5.), (-9., 5.));
            line((-5., -3.), (-5., 3.));
            line((5., -3.), (5., 3.));
            line((9., -5.), (9., 5.));
        }
        Sheet::Rosa => {
            p.circle_stroke(p2(c.x - 4., c.y - 4.), 3.5, s);
            p.circle_stroke(p2(c.x + 4., c.y - 4.), 3.5, s);
            line((-9., 7.), (-9., 3.));
            line((-9., 3.), (1., 3.));
            line((1., 3.), (1., 7.));
            line((7., 7.), (7., 3.));
            line((7., 3.), (9., 3.));
        }
        Sheet::Energia => {
            p.add(Shape::convex_polygon(
                vec![
                    p2(c.x + 2., c.y - 10.),
                    p2(c.x - 6., c.y + 1.),
                    p2(c.x - 1., c.y + 1.),
                    p2(c.x - 3., c.y + 10.),
                    p2(c.x + 6., c.y - 2.),
                    p2(c.x + 1., c.y - 2.),
                ],
                Color32::TRANSPARENT,
                s,
            ));
        }
        Sheet::Statistiche => {
            line((-8., 8.), (-8., 0.));
            line((-3., 8.), (-3., -5.));
            line((3., 8.), (3., 2.));
            line((8., 8.), (8., -8.));
            line((-10., 8.), (10., 8.));
        }
        Sheet::Cronaca => {
            line((-7., -9.), (5., -9.));
            line((5., -9.), (8., -6.));
            line((8., -6.), (8., 9.));
            line((8., 9.), (-7., 9.));
            line((-7., 9.), (-7., -9.));
            line((5., -9.), (5., -6.));
            line((5., -6.), (8., -6.));
            line((-4., -2.), (5., -2.));
            line((-4., 2.), (5., 2.));
            line((-4., 6.), (5., 6.));
        }
        Sheet::Appuntamenti => {
            p.circle_stroke(c, 9., s);
            line((0., 0.), (0., -6.));
            line((0., 0.), (5., 2.));
        }
    }
}

/// Returns the observed cognitive level (0..=3) of player `p` for attribute `attr`,
/// biased by role and age, then clamped.
#[must_use]
#[allow(clippy::cast_sign_loss)]
pub(crate) fn observed_level(p: &Player, attr: &str) -> usize {
    let mut state = u64::from(p.0)
        .wrapping_mul(2_862_933_555_777_941_757)
        .wrapping_add(3_037_000_493);
    for b in attr.bytes() {
        state = state.wrapping_mul(31).wrapping_add(u64::from(b));
    }
    let mut level = ((state >> 33) % 4) as i32;
    let role = p.2;
    let attack = role.contains("Attaccante") || role.contains("Esterno");
    let defense = role.contains("Terzino") || role.contains("Portiere");
    let mid = role.contains("Centrocampista");
    if matches!(attr, "Dribbling" | "Cross" | "Primo controllo") && attack {
        level += 1;
    }
    if matches!(attr, "Marcatura" | "Intercetto" | "Contrasto" | "Copertura") && defense {
        level += 1;
    }
    if matches!(attr, "Passaggio" | "Visione" | "Lettura") && mid {
        level += 1;
    }
    if matches!(attr, "Colpo di testa" | "Gioco aereo") && defense {
        level += 1;
    }
    if matches!(attr, "Velocità" | "Accelerazione") && p.3 >= 32 {
        level -= 1;
    }
    if p.3 <= 19 && matches!(attr, "Decisione" | "Lettura" | "Anticipo") {
        level -= 1;
    }
    level.clamp(0, 3) as usize
}

/// Draws `level` filled dots (out of 4) in `club` color, the rest in `line`.
pub(crate) fn dots(ui: &mut egui::Ui, level: usize, pal: Palette) {
    ui.horizontal(|ui| {
        for k in 0..4 {
            let color = if k <= level { pal.club } else { pal.line };
            ui.painter()
                .circle_filled(ui.cursor().min + v2(4., 7.), 3., color);
            ui.add_space(10.);
        }
    });
}

/// Draws a row: a muted `label` and a cycling button over `options`; clicking advances `index`.
pub(crate) fn edit_row(
    ui: &mut egui::Ui,
    label: &str,
    options: &[&str],
    index: &mut usize,
    pal: Palette,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(10.5).color(pal.muted));
        let value = options[*index % options.len()];
        let b = egui::Button::new(RichText::new(value).size(10.5).strong()).frame(false);
        if ui.add(b).clicked() {
            *index = (*index + 1) % options.len();
        }
    });
}

/// Draws a framed panel: strong `title` followed by `rows` of muted key / strong value.
pub(crate) fn panel<S: Into<String> + Clone>(
    ui: &mut egui::Ui,
    title: &str,
    rows: &[(&str, S)],
    pal: Palette,
) {
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0_f32, pal.line))
        .corner_radius(10)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(10.5).strong());
            for (k, v) in rows {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(*k).size(10.5).color(pal.muted));
                    ui.label(RichText::new(v.clone().into()).strong());
                });
            }
        });
}

/// Draws a stylised player portrait (skin, hair, face) inside `r`, keyed by `id`.
pub(crate) fn portrait(ui: &egui::Ui, r: Rect, id: u32, pal: Palette) {
    let p = ui.painter();
    let c = r.center();
    let skins = [
        rgb(0xE8, 0xC2, 0x9E),
        rgb(0xC9, 0x96, 0x6E),
        rgb(0x8D, 0x5E, 0x43),
        rgb(0xF0, 0xD4, 0xB8),
    ];
    let hairs = [
        rgb(0x2B, 0x1F, 0x18),
        rgb(0x5A, 0x3A, 0x22),
        rgb(0x9A, 0x7A, 0x4E),
    ];
    let skin = skins[(id as usize) % 4];
    let hair = hairs[(id as usize / 3) % 3];
    p.rect_filled(r, CornerRadius::same(10), pal.bg);
    p.add(Shape::convex_polygon(
        vec![
            p2(c.x - 27., r.max.y),
            p2(c.x + 27., r.max.y),
            p2(c.x + 17., c.y + 12.),
            p2(c.x - 17., c.y + 12.),
        ],
        pal.club,
        egui::Stroke::NONE,
    ));
    let head = p2(c.x, c.y - 7.);
    p.rect_filled(
        Rect::from_center_size(p2(c.x, c.y + 10.), Vec2::new(11., 14.)),
        CornerRadius::same(2),
        skin,
    );
    p.circle_filled(p2(head.x - 13., head.y + 1.), 3., skin);
    p.circle_filled(p2(head.x + 13., head.y + 1.), 3., skin);
    p.circle_filled(head, 13., skin);
    match id % 4 {
        0 => {
            p.add(Shape::convex_polygon(
                vec![
                    p2(head.x - 14., head.y - 4.),
                    p2(head.x - 12., head.y - 15.),
                    p2(head.x + 12., head.y - 15.),
                    p2(head.x + 14., head.y - 4.),
                    p2(head.x + 8., head.y - 9.),
                    p2(head.x - 8., head.y - 9.),
                ],
                hair,
                egui::Stroke::NONE,
            ));
        }
        1 => {
            p.circle_filled(p2(head.x, head.y - 9.), 12., hair);
        }
        2 => {
            p.circle_filled(p2(head.x + 8., head.y - 8.), 8., hair);
            p.circle_filled(p2(head.x, head.y - 12.), 8., hair);
        }
        _ => {
            p.circle_filled(p2(head.x, head.y - 10.), 11., hair);
        }
    }
    let ink = rgb(0x22, 0x1A, 0x14);
    let s = egui::Stroke::new(1.0_f32, ink);
    p.line_segment(
        [p2(head.x - 8., head.y - 4.), p2(head.x - 3., head.y - 5.)],
        s,
    );
    p.line_segment(
        [p2(head.x + 3., head.y - 5.), p2(head.x + 8., head.y - 4.)],
        s,
    );
    p.circle_filled(p2(head.x - 5., head.y - 1.), 1.5, ink);
    p.circle_filled(p2(head.x + 5., head.y - 1.), 1.5, ink);
    p.line_segment(
        [p2(head.x - 3., head.y + 6.), p2(head.x + 3., head.y + 6.)],
        s,
    );
}
