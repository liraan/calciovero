//! Android GUI for Calcio Vero - fedele ai prototipi Android-A / Android-C.
//! A = portrait (lavagna + cassetto), C = landscape (lavagna + linguette).
#![allow(missing_docs)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::suboptimal_flops)]
#![allow(clippy::too_many_arguments)]

use ds_career::{Absence, Career, Decision, News};
use ds_gui_view::{MatchView, Palette};
use ds_world::Pack;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ViewMode {
    A,
    C,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scenario {
    Settimana,
    Partita,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Con,
    Trans,
    Senza,
}
/// The seat the human plays (decisions AI-AK): it decides the rooms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seat {
    Allenatore,
}

/// A room of the rail (decision BP). Club and Io join when their modules
/// exist: no dead icons (BO).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Room {
    Tattica = 0,
    Oggi = 1,
    Squadra = 2,
    Competizioni = 3,
    Partita = 4,
}

impl Room {
    /// The rooms a seat may enter, in the rail's order. The first is the
    /// home, the board as on the desktop; during a match the match takes
    /// its place, with the board among its pages.
    const fn of_seat(seat: Seat, match_on: bool) -> &'static [Self] {
        match (seat, match_on) {
            (Seat::Allenatore, false) => {
                &[Self::Tattica, Self::Oggi, Self::Squadra, Self::Competizioni]
            }
            (Seat::Allenatore, true) => {
                &[Self::Partita, Self::Oggi, Self::Squadra, Self::Competizioni]
            }
        }
    }
    const fn pages(self) -> &'static [Page] {
        match self {
            Self::Tattica => &[Page::Lavagna],
            Self::Oggi => &[Page::Giornata, Page::Posta],
            Self::Squadra => &[Page::Rosa],
            Self::Competizioni => &[Page::Classifica, Page::Calendario],
            Self::Partita => &[
                Page::Campo,
                Page::Statistiche,
                Page::Cambi,
                Page::Lavagna,
                Page::Istruzioni,
            ],
        }
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Tattica => "Tactics",
            Self::Oggi => "Today",
            Self::Squadra => "Squad",
            Self::Competizioni => "League",
            Self::Partita => "Match",
        }
    }
    const fn icon(self) -> RailIcon {
        match self {
            Self::Tattica | Self::Partita => RailIcon::Lavagna,
            Self::Oggi => RailIcon::Giornata,
            Self::Squadra => RailIcon::Rosa,
            Self::Competizioni => RailIcon::Statistiche,
        }
    }
}

/// A page of a room: at most five per room, two levels, never three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Campo,
    Statistiche,
    Cambi,
    Istruzioni,
    Giornata,
    Posta,
    Rosa,
    Lavagna,
    Classifica,
    Calendario,
}

impl Page {
    const fn room(self) -> Room {
        match self {
            Self::Giornata | Self::Posta => Room::Oggi,
            Self::Campo | Self::Statistiche | Self::Cambi | Self::Istruzioni => Room::Partita,
            Self::Rosa => Room::Squadra,
            Self::Lavagna => Room::Tattica,
            Self::Classifica | Self::Calendario => Room::Competizioni,
        }
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Campo => "Pitch",
            Self::Statistiche => "Stats",
            Self::Cambi => "Subs",
            Self::Istruzioni => "Instructions",
            Self::Giornata => "Day",
            Self::Posta => "Inbox",
            Self::Rosa => "Squad",
            Self::Lavagna => "Board",
            Self::Classifica => "Table",
            Self::Calendario => "Fixtures",
        }
    }
}

/// A message of the post, with the page it leads to.
struct Message {
    day: u32,
    title: String,
    detail: String,
    to: Page,
}

/// The screen presets (decision BP): the same shell, measured for the
/// phone in the hand. Chosen by the short side, in dp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    /// An older or smaller phone: about 640 x 360.
    Piccolo,
    /// Most phones: about 844 x 390.
    Medio,
    /// A tablet: 600 dp and more on the short side.
    Grande,
}

impl Preset {
    /// The preset for a screen of `size` dp.
    #[must_use]
    pub fn of(size: Vec2) -> Self {
        let short = size.x.min(size.y);
        if short < 380.0 {
            Self::Piccolo
        } else if short < 600.0 {
            Self::Medio
        } else {
            Self::Grande
        }
    }
}

/// The measures of a preset. Every touch target stays at least 48 px.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    preset: Preset,
    bar: f32,
    rail: f32,
    item_max: f32,
    days: u32,
    text: f32,
}

impl Metrics {
    const fn of(preset: Preset) -> Self {
        match preset {
            Preset::Piccolo => Self {
                preset,
                bar: 48.0,
                rail: 64.0,
                item_max: 52.0,
                days: 5,
                text: 1.0,
            },
            Preset::Medio => Self {
                preset,
                bar: 52.0,
                rail: 72.0,
                item_max: 56.0,
                days: 7,
                text: 1.0,
            },
            Preset::Grande => Self {
                preset,
                bar: 56.0,
                rail: 80.0,
                item_max: 60.0,
                days: 7,
                text: 1.0,
            },
        }
    }
}

/// A text size scaled for the preset, never under 10 px.
fn fs(k: f32, size: f32) -> f32 {
    (size * k).max(10.0)
}
fn fp(k: f32, size: f32) -> FontId {
    FontId::proportional(fs(k, size))
}
fn fm(k: f32, size: f32) -> FontId {
    FontId::monospace(fs(k, size))
}

/// The count of unread messages, on an icon or a tab.
fn badge(p: &egui::Painter, at: Pos2, n: usize) {
    p.circle_filled(at, 8.0, Colors::ACCENT);
    p.text(
        at,
        Align2::CENTER_CENTER,
        n.min(99).to_string(),
        FontId::proportional(10.0),
        Colors::HOME_TXT,
    );
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ATab {
    Cronaca,
    Istruzioni,
    Statistiche,
    Formazione,
    Perche,
}

struct Colors;
impl Colors {
    const BG: Color32 = Color32::from_rgb(0x0E, 0x11, 0x14);
    const RAIL: Color32 = Color32::from_rgb(0x05, 0x06, 0x08);
    const PANEL: Color32 = Color32::from_rgb(0x16, 0x1B, 0x20);
    const PANEL2: Color32 = Color32::from_rgb(0x1D, 0x24, 0x2B);
    const LINE: Color32 = Color32::from_rgb(0x2A, 0x32, 0x3B);
    const TEXT: Color32 = Color32::from_rgb(0xE9, 0xEC, 0xEF);
    const MUTED: Color32 = Color32::from_rgb(0xA3, 0xAD, 0xB8);
    const ACCENT: Color32 = Color32::from_rgb(0xF0, 0xB0, 0x4A);
    const HOME: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x5D);
    const AWAY: Color32 = Color32::from_rgb(0x6E, 0xA0, 0xFF);
    const HOME_TXT: Color32 = Color32::from_rgb(0x1A, 0x12, 0x06);
    const AWAY_TXT: Color32 = Color32::from_rgb(0x0E, 0x11, 0x14);
    const CLUB_BG: Color32 = Color32::from_rgb(0x6E, 0x1E, 0x2A);
    const CLUB_FG: Color32 = Color32::from_rgb(0xF2, 0xE6, 0xD0);
}

#[derive(Clone, Copy)]
enum RailIcon {
    Rosa,
    Giornata,
    Lavagna,
    Statistiche,
}

/// Same line work as the desktop `GuiApp` `draw_icon`, in a 40x40 box.
fn draw_rail_icon(ui: &egui::Ui, r: Rect, icon: RailIcon, color: Color32) {
    let p = ui.painter();
    let s = Stroke::new(1.6_f32, color);
    let c = r.center();
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment(
            [
                Pos2::new(c.x + a.0, c.y + a.1),
                Pos2::new(c.x + b.0, c.y + b.1),
            ],
            s,
        );
    };
    match icon {
        RailIcon::Giornata => {
            line((-9., -7.), (9., -7.));
            line((-9., -7.), (-9., 8.));
            line((9., -7.), (9., 8.));
            line((-9., 8.), (9., 8.));
            line((-9., -2.), (9., -2.));
            line((-5., -10.), (-5., -4.));
            line((5., -10.), (5., -4.));
        }
        RailIcon::Rosa => {
            p.circle_stroke(Pos2::new(c.x - 4., c.y - 4.), 3.5, s);
            p.circle_stroke(Pos2::new(c.x + 4., c.y - 4.), 3.5, s);
            line((-9., 7.), (-9., 3.));
            line((-9., 3.), (1., 3.));
            line((1., 3.), (1., 7.));
            line((7., 7.), (7., 3.));
            line((7., 3.), (9., 3.));
        }
        RailIcon::Lavagna => {
            line((-10., -7.), (10., -7.));
            line((-10., 7.), (10., 7.));
            line((-10., -7.), (-10., 7.));
            line((10., -7.), (10., 7.));
            line((0., -7.), (0., 7.));
            p.circle_stroke(c, 3.0, s);
        }
        RailIcon::Statistiche => {
            line((-8., 8.), (-8., 0.));
            line((-3., 8.), (-3., -5.));
            line((3., 8.), (3., 2.));
            line((8., 8.), (8., -8.));
            line((-10., 8.), (10., 8.));
        }
    }
}

/// One line of text cut with an ellipsis at `width`, never past the panel.
fn fit_text(p: &egui::Painter, pos: Pos2, text: &str, font: FontId, color: Color32, width: f32) {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_string(),
        egui::TextFormat::simple(font, color),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let galley = p.layout_job(job);
    p.galley(pos, galley, color);
}

/// The role in words.
fn role_name(role: &str) -> &str {
    match role {
        "goalkeeper" => "goalkeeper",
        "full_back" => "full back",
        "centre_back" => "centre back",
        "wide_midfielder" => "wide midfielder",
        "central_midfielder" => "central midfielder",
        "striker" => "striker",
        other => other,
    }
}

/// The half title follows the record's half: the first half in stoppage can
/// show 45' or more without being the second half.
fn half_title(minute: u32, second_half: bool) -> String {
    format!(
        "{minute}' · {}",
        if second_half {
            "secondo tempo"
        } else {
            "primo tempo"
        }
    )
}

pub struct AndroidApp {
    career: Option<Career>,
    view: ViewMode,
    scenario: Scenario,
    phase: Phase,
    a_tab: ATab,
    selected_day: i32,
    view_day: i32,
    match_view: MatchView,
    quick: [bool; 6],
    page: Page,
    last_page: [Page; 5],
    post_read: usize,
    m: Metrics,
    room: Room,
    view_25d: bool,
    sub_out: Option<ds_core::ids::PlayerId>,
    sub_in: Option<ds_core::ids::PlayerId>,
    picked: Option<usize>,
}

impl Default for AndroidApp {
    fn default() -> Self {
        let career = Career::new(Pack::v1(), 42, 0).ok();
        let selected_day = career
            .as_ref()
            .map_or(0, |c| i32::try_from(c.day()).unwrap_or(0));
        Self {
            career,
            view: ViewMode::A,
            scenario: Scenario::Settimana,
            phase: Phase::Con,
            a_tab: ATab::Cronaca,
            selected_day,
            view_day: selected_day,
            match_view: {
                let mut v = MatchView::new(42).expect("the seed's fixture");
                // The bench's view: the whole pitch, still; the score lives
                // in the top bar only.
                v.hold_whole_pitch();
                v.hide_overlay();
                v.set_min_token_px(9.0);
                v
            },
            quick: [true, false, false, false, false, false],
            page: Page::Lavagna,
            last_page: [
                Page::Lavagna,
                Page::Giornata,
                Page::Rosa,
                Page::Classifica,
                Page::Campo,
            ],
            post_read: 0,
            m: Metrics::of(Preset::Medio),
            room: Room::Tattica,
            view_25d: true,
            sub_out: None,
            sub_in: None,
            picked: None,
        }
    }
}

impl AndroidApp {
    /// For the browser preview: the career moved on by `days` days, so the
    /// post, the table and the calendar have something to show.
    #[must_use]
    pub fn after_days(days: u32) -> Self {
        let mut app = Self::default();
        for _ in 0..days {
            app.advance();
        }
        app
    }
    fn team_colors(&self) -> (Color32, Color32) {
        self.career.as_ref().map_or(
            (
                Color32::from_rgb(0x6E, 0x1E, 0x2A),
                Color32::from_rgb(0xF2, 0xE6, 0xD0),
            ),
            |c| {
                c.clubs().get(c.club() as usize).map_or(
                    (
                        Color32::from_rgb(0x6E, 0x1E, 0x2A),
                        Color32::from_rgb(0xF2, 0xE6, 0xD0),
                    ),
                    |cl| {
                        (
                            Color32::from_rgb(cl.colours[0][0], cl.colours[0][1], cl.colours[0][2]),
                            Color32::from_rgb(cl.colours[1][0], cl.colours[1][1], cl.colours[1][2]),
                        )
                    },
                )
            },
        )
    }
    fn club_name(&self) -> String {
        self.career.as_ref().map_or_else(
            || "Home".to_string(),
            |c| {
                c.clubs()
                    .get(c.club() as usize)
                    .map_or("Home", |cl| cl.name.as_str())
                    .to_string()
            },
        )
    }
    fn advance(&mut self) {
        if let Some(c) = self.career.as_mut() {
            let _ = c.advance();
            self.selected_day = i32::try_from(c.day()).unwrap_or(self.selected_day);
            self.view_day = self.selected_day;
        }
    }

    fn paint_pitch(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let palette = Palette {
            grass: Color32::from_rgb(0x14, 0x35, 0x28),
            stripe: Color32::from_rgb(0x18, 0x3C, 0x2E),
            chalk: Color32::from_rgba_unmultiplied(233, 236, 239, 100),
            home: Colors::HOME,
            home_ink: Colors::HOME_TXT,
            away: Colors::AWAY,
            away_ink: Colors::AWAY_TXT,
            referee: Colors::MUTED,
            ball: Color32::WHITE,
            time: Colors::TEXT,
        };
        self.match_view.paint(ui, rect, &palette);
    }

    /// The broadcast minute read from the record's `mm:ss` clock.
    fn minute(&self) -> u32 {
        self.match_view
            .clock()
            .split(':')
            .next()
            .unwrap_or("0")
            .parse()
            .unwrap_or(0)
    }

    const fn week_pitch_positions(phase: Phase) -> [(f32, f32); 11] {
        match phase {
            Phase::Con => [
                (0.06, 0.50),
                (0.32, 0.88),
                (0.22, 0.64),
                (0.22, 0.36),
                (0.32, 0.12),
                (0.58, 0.90),
                (0.38, 0.58),
                (0.46, 0.40),
                (0.58, 0.10),
                (0.70, 0.42),
                (0.66, 0.60),
            ],
            Phase::Trans => [
                (0.06, 0.50),
                (0.36, 0.84),
                (0.28, 0.62),
                (0.28, 0.40),
                (0.36, 0.16),
                (0.60, 0.78),
                (0.52, 0.58),
                (0.54, 0.42),
                (0.60, 0.22),
                (0.66, 0.46),
                (0.64, 0.56),
            ],
            Phase::Senza => [
                (0.06, 0.50),
                (0.20, 0.82),
                (0.18, 0.60),
                (0.18, 0.40),
                (0.20, 0.18),
                (0.34, 0.80),
                (0.32, 0.58),
                (0.32, 0.42),
                (0.34, 0.20),
                (0.48, 0.44),
                (0.48, 0.58),
            ],
        }
    }

    fn paint_week_pitch(ui: &egui::Ui, rect: Rect, vertical: bool, phase: Phase) {
        let p = ui.painter_at(rect);
        p.rect_filled(
            rect,
            CornerRadius::ZERO,
            Color32::from_rgb(0x14, 0x35, 0x28),
        );
        let line = Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(233, 236, 239, 100));
        let inner = rect.shrink(8.0);
        p.rect_stroke(inner, CornerRadius::ZERO, line, StrokeKind::Middle);
        if vertical {
            p.line_segment(
                [
                    Pos2::new(inner.left(), inner.center().y),
                    Pos2::new(inner.right(), inner.center().y),
                ],
                line,
            );
        } else {
            p.line_segment(
                [
                    Pos2::new(inner.center().x, inner.top()),
                    Pos2::new(inner.center().x, inner.bottom()),
                ],
                line,
            );
            p.circle_stroke(inner.center(), inner.height() * 0.13, line);
        }
        for (i, (x, y)) in Self::week_pitch_positions(phase).iter().enumerate() {
            let (px, py) = if vertical { (*y, *x) } else { (*x, *y) };
            let dot = Pos2::new(
                rect.left() + px * rect.width(),
                rect.top() + py * rect.height(),
            );
            p.circle_filled(dot, 13.0, Colors::HOME);
            p.text(
                dot,
                Align2::CENTER_CENTER,
                ((b'A' + i as u8) as char).to_string(),
                FontId::proportional(11.0),
                Colors::HOME_TXT,
            );
        }
    }

    fn top_bar_a(&mut self, ui: &egui::Ui, rect: Rect) {
        let (team, fg) = self.team_colors();
        ui.painter().rect_filled(rect, CornerRadius::ZERO, team);
        let logo = Rect::from_min_size(
            Pos2::new(rect.min.x + 10.0, rect.center().y - 18.0),
            Vec2::splat(36.0),
        );
        if ui
            .interact(logo, ui.id().with("logo"), Sense::click())
            .clicked()
        {
            self.scenario = Scenario::Settimana;
        }
        ui.painter()
            .circle_stroke(logo.center(), 14.0, Stroke::new(2.0_f32, Colors::ACCENT));
        ui.painter().text(
            logo.center(),
            Align2::CENTER_CENTER,
            "CV",
            FontId::proportional(11.0),
            fg,
        );
        let minute = self.minute();
        let title = if self.scenario == Scenario::Partita {
            half_title(minute, self.match_view.is_second_half())
        } else {
            "Giovedì 13 · settimana 11".to_string()
        };
        let sub = if self.scenario == Scenario::Partita {
            format!("Serie di prova · {} – Real Valcastello", self.club_name())
        } else {
            "Gioca sabato in casa".to_string()
        };
        ui.painter().text(
            Pos2::new(rect.min.x + 58.0, rect.center().y - 8.0),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(15.0),
            fg,
        );
        ui.painter().text(
            Pos2::new(rect.min.x + 58.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            sub,
            FontId::proportional(11.0),
            fg.gamma_multiply(0.75),
        );
        let pause = Rect::from_center_size(
            Pos2::new(rect.max.x - 30.0, rect.center().y),
            Vec2::splat(40.0),
        );
        if ui
            .interact(pause, ui.id().with("pause"), Sense::click())
            .clicked()
            && self.scenario == Scenario::Partita
        {
            self.match_view.toggle();
        }
        ui.painter()
            .rect_filled(pause, CornerRadius::same(10), fg.gamma_multiply(0.12));
        let ic = pause.center();
        if self.scenario == Scenario::Partita && self.match_view.is_playing() {
            ui.painter().rect_filled(
                Rect::from_center_size(ic - Vec2::new(4.0, 0.0), Vec2::new(3.0, 14.0)),
                CornerRadius::ZERO,
                fg,
            );
            ui.painter().rect_filled(
                Rect::from_center_size(ic + Vec2::new(4.0, 0.0), Vec2::new(3.0, 14.0)),
                CornerRadius::ZERO,
                fg,
            );
        } else {
            ui.painter().text(
                ic,
                Align2::CENTER_CENTER,
                "▶",
                FontId::proportional(16.0),
                fg,
            );
        }
    }

    fn score_strip(&self, ui: &egui::Ui, rect: Rect) {
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, Colors::PANEL);
        ui.painter().line_segment(
            [
                Pos2::new(rect.left(), rect.bottom()),
                Pos2::new(rect.right(), rect.bottom()),
            ],
            Stroke::new(1.0_f32, Colors::LINE),
        );
        let y = rect.center().y;
        let cx = rect.center().x;
        let (home, away) = self.match_view.score();
        ui.painter().rect_filled(
            Rect::from_center_size(Pos2::new(cx - 110.0, y), Vec2::splat(10.0)),
            CornerRadius::same(2),
            Colors::HOME,
        );
        ui.painter().text(
            Pos2::new(cx - 92.0, y),
            Align2::LEFT_CENTER,
            self.club_name(),
            FontId::proportional(14.0),
            Colors::TEXT,
        );
        ui.painter().text(
            Pos2::new(cx, y),
            Align2::CENTER_CENTER,
            format!("{home} – {away}"),
            FontId::monospace(20.0),
            Colors::TEXT,
        );
        ui.painter().text(
            Pos2::new(cx + 60.0, y),
            Align2::LEFT_CENTER,
            "Valcastello",
            FontId::proportional(14.0),
            Colors::TEXT,
        );
        ui.painter().rect_filled(
            Rect::from_center_size(Pos2::new(cx + 138.0, y), Vec2::splat(10.0)),
            CornerRadius::same(2),
            Colors::AWAY,
        );
    }

    fn quick_bar(&mut self, ui: &egui::Ui, rect: Rect) {
        let labels = [
            "More pressing",
            "Higher line",
            "Play wider",
            "Go long",
            "Waste time",
            "All forward",
        ];
        let mut x = rect.min.x + 8.0;
        for (i, lab) in labels.iter().enumerate() {
            let w = lab.len() as f32 * 7.2 + 24.0;
            let r = Rect::from_min_size(Pos2::new(x, rect.min.y + 6.0), Vec2::new(w, 40.0));
            if ui
                .interact(r, ui.id().with(("q", i)), Sense::click())
                .clicked()
            {
                self.quick[i] = !self.quick[i];
            }
            let on = self.quick[i];
            ui.painter().rect_filled(
                r,
                CornerRadius::same(20),
                if on {
                    Colors::ACCENT
                } else {
                    Color32::from_rgba_unmultiplied(14, 17, 20, 235)
                },
            );
            ui.painter().rect_stroke(
                r,
                CornerRadius::same(20),
                Stroke::new(1.0_f32, if on { Colors::ACCENT } else { Colors::LINE }),
                StrokeKind::Middle,
            );
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                *lab,
                FontId::proportional(12.0),
                if on {
                    Color32::from_rgb(0x1A, 0x12, 0x06)
                } else {
                    Colors::TEXT
                },
            );
            x += w + 8.0;
            if x > rect.max.x - 20.0 {
                break;
            }
        }
    }

    fn drawer_a(&mut self, ui: &egui::Ui, rect: Rect) {
        ui.painter().rect_filled(
            rect,
            CornerRadius {
                nw: 22,
                ne: 22,
                sw: 0,
                se: 0,
            },
            Colors::PANEL,
        );
        ui.painter().rect_filled(
            Rect::from_center_size(
                Pos2::new(rect.center().x, rect.min.y + 12.0),
                Vec2::new(40.0, 5.0),
            ),
            CornerRadius::same(3),
            Colors::LINE,
        );
        let tabs = [
            (ATab::Cronaca, "Cronaca"),
            (ATab::Istruzioni, "Istruzioni"),
            (ATab::Statistiche, "Statistiche"),
            (ATab::Formazione, "Formazione"),
            (ATab::Perche, "Perché"),
        ];
        let mut tx = rect.min.x + 12.0;
        for (tab, label) in tabs {
            let tw = label.len() as f32 * 7.5 + 24.0;
            let tr = Rect::from_min_size(Pos2::new(tx, rect.min.y + 28.0), Vec2::new(tw, 38.0));
            if ui
                .interact(tr, ui.id().with(("tab", label)), Sense::click())
                .clicked()
            {
                self.a_tab = tab;
            }
            let active = self.a_tab == tab;
            ui.painter().rect_filled(
                tr,
                CornerRadius::same(19),
                if active {
                    Colors::PANEL2
                } else {
                    Color32::TRANSPARENT
                },
            );
            ui.painter().rect_stroke(
                tr,
                CornerRadius::same(19),
                Stroke::new(1.0_f32, if active { Colors::ACCENT } else { Colors::LINE }),
                StrokeKind::Middle,
            );
            ui.painter().text(
                tr.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(12.0),
                Colors::TEXT,
            );
            tx += tw + 8.0;
            if tx > rect.max.x - 30.0 {
                break;
            }
        }
        let body = Rect::from_min_max(
            Pos2::new(rect.min.x + 16.0, rect.min.y + 74.0),
            rect.max - Vec2::new(16.0, 8.0),
        );
        self.paint_drawer_body(ui, body);
    }

    fn paint_drawer_body(&self, ui: &egui::Ui, body: Rect) {
        let p = ui.painter_at(body);
        match self.a_tab {
            ATab::Cronaca => {
                let rows = self.match_view.commentary(8);
                let mut y = body.min.y;
                for row in rows {
                    let goal = row.contains("GOAL");
                    p.text(
                        Pos2::new(body.min.x, y + 10.0),
                        Align2::LEFT_CENTER,
                        row,
                        FontId::proportional(13.0),
                        if goal { Colors::ACCENT } else { Colors::TEXT },
                    );
                    y += 34.0;
                    p.line_segment(
                        [Pos2::new(body.min.x, y), Pos2::new(body.max.x, y)],
                        Stroke::new(1.0_f32, Colors::LINE),
                    );
                    if y > body.max.y - 10.0 {
                        break;
                    }
                }
            }
            ATab::Istruzioni => {
                let labels = [
                    "More pressing",
                    "Higher line",
                    "Play wider",
                    "Go long",
                    "Waste time",
                    "All forward",
                ];
                for (i, lab) in labels.iter().enumerate() {
                    let r = Rect::from_min_size(
                        Pos2::new(body.min.x, body.min.y + i as f32 * 38.0),
                        Vec2::new(body.width().min(320.0), 32.0),
                    );
                    let on = self.quick[i];
                    p.rect_filled(
                        r,
                        CornerRadius::same(8),
                        if on {
                            Colors::ACCENT.gamma_multiply(0.2)
                        } else {
                            Color32::TRANSPARENT
                        },
                    );
                    p.text(
                        r.left_center() + Vec2::new(8.0, 0.0),
                        Align2::LEFT_CENTER,
                        *lab,
                        FontId::proportional(13.0),
                        if on { Colors::ACCENT } else { Colors::TEXT },
                    );
                }
            }
            ATab::Statistiche => {
                let stats = [
                    ("Possession", "52%", "48%"),
                    ("Shots", "7", "5"),
                    ("On target", "3", "2"),
                    ("xG", "0.8", "1.1"),
                    ("Falli", "9", "11"),
                ];
                let mut y = body.min.y;
                for (n, h, a) in stats {
                    p.text(
                        Pos2::new(body.min.x + body.width() * 0.5, y + 10.0),
                        Align2::CENTER_CENTER,
                        n,
                        FontId::proportional(12.0),
                        Colors::MUTED,
                    );
                    p.text(
                        Pos2::new(body.min.x + 30.0, y + 10.0),
                        Align2::LEFT_CENTER,
                        h,
                        FontId::monospace(13.0),
                        Colors::TEXT,
                    );
                    p.text(
                        Pos2::new(body.max.x - 30.0, y + 10.0),
                        Align2::RIGHT_CENTER,
                        a,
                        FontId::monospace(13.0),
                        Colors::TEXT,
                    );
                    y += 32.0;
                }
            }
            ATab::Formazione => {
                p.text(
                    body.min + Vec2::new(0.0, 10.0),
                    Align2::LEFT_TOP,
                    "4-3-3 · Energia",
                    FontId::proportional(13.0),
                    Colors::MUTED,
                );
                let mut y = body.min.y + 34.0;
                if let Some(c) = &self.career {
                    for m in c.squad().iter().take(11) {
                        p.text(
                            Pos2::new(body.min.x, y),
                            Align2::LEFT_CENTER,
                            format!("{} {}", m.shirt, m.name),
                            FontId::proportional(12.0),
                            Colors::TEXT,
                        );
                        let en = ((1.0 - m.tired).clamp(0.0, 1.0) * 100.0) as i32;
                        p.text(
                            Pos2::new(body.max.x - 4.0, y),
                            Align2::RIGHT_CENTER,
                            format!("{en}%"),
                            FontId::monospace(11.0),
                            Colors::MUTED,
                        );
                        y += 24.0;
                        if y > body.max.y - 8.0 {
                            break;
                        }
                    }
                }
            }
            ATab::Perche => {
                p.text(
                    body.min + Vec2::new(0.0, 10.0),
                    Align2::LEFT_TOP,
                    "62' · AWAY 6",
                    FontId::proportional(11.0),
                    Colors::ACCENT,
                );
                p.text(
                    body.min + Vec2::new(0.0, 30.0),
                    Align2::LEFT_TOP,
                    "Tiro forte da 31 m",
                    FontId::proportional(15.0),
                    Colors::TEXT,
                );
                p.text(
                    body.min + Vec2::new(0.0, 54.0),
                    Align2::LEFT_TOP,
                    "L'azione nasce 2 s prima: Home 6 spazza,\nloro la riconquistano.",
                    FontId::proportional(12.0),
                    Colors::MUTED,
                );
            }
        }
    }

    fn paint_a_partita(&mut self, ui: &mut egui::Ui, full: Rect) {
        let top = Rect::from_min_size(full.min, Vec2::new(full.width(), 60.0));
        let strip = Rect::from_min_size(
            Pos2::new(full.min.x, top.max.y),
            Vec2::new(full.width(), 52.0),
        );
        let drawer_h = 320.0_f32.min(full.height() * 0.42);
        let quick = Rect::from_min_size(
            Pos2::new(full.min.x, full.max.y - drawer_h - 54.0),
            Vec2::new(full.width(), 54.0),
        );
        let pitch = Rect::from_min_max(
            Pos2::new(full.min.x + 12.0, strip.max.y + 8.0),
            Pos2::new(full.max.x - 12.0, quick.min.y - 4.0),
        );
        let drawer = Rect::from_min_size(
            Pos2::new(full.min.x, full.max.y - drawer_h),
            Vec2::new(full.width(), drawer_h),
        );
        self.top_bar_a(ui, top);
        self.score_strip(ui, strip);
        self.paint_pitch(ui, pitch);
        self.quick_bar(ui, quick);
        self.drawer_a(ui, drawer);
    }

    fn paint_a_settimana(&mut self, ui: &egui::Ui, full: Rect) {
        let top = Rect::from_min_size(full.min, Vec2::new(full.width(), 60.0));
        let strip = Rect::from_min_size(
            Pos2::new(full.min.x, top.max.y),
            Vec2::new(full.width(), 48.0),
        );
        ui.painter()
            .rect_filled(strip, CornerRadius::ZERO, Colors::PANEL);
        let days = [
            "LUN\n10", "MAR\n11", "MER\n12", "GIO\n13", "VEN\n14", "SAB\n15", "DOM\n16",
        ];
        let dw = strip.width() / 7.0;
        for (i, d) in days.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(strip.min.x + i as f32 * dw, strip.min.y),
                Vec2::new(dw, strip.height()),
            );
            if ui
                .interact(r, ui.id().with(("day", i)), Sense::click())
                .clicked()
            {
                self.view_day = i as i32;
                if i == 5 {
                    self.scenario = Scenario::Partita;
                    self.match_view.rewind();
                }
            }
            let sel = self.view_day == i as i32;
            if sel {
                ui.painter().rect_filled(
                    r.shrink2(Vec2::new(4.0, 4.0)),
                    CornerRadius::same(8),
                    Colors::PANEL2,
                );
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                *d,
                FontId::proportional(10.0),
                if sel { Colors::ACCENT } else { Colors::MUTED },
            );
        }
        let phase_bar = Rect::from_min_size(
            Pos2::new(full.min.x, strip.max.y),
            Vec2::new(full.width(), 44.0),
        );
        let phases = [
            (Phase::Con, "In possession"),
            (Phase::Trans, "Transition"),
            (Phase::Senza, "Out of possession"),
        ];
        let pw = phase_bar.width() / 3.0;
        for (i, (ph, lab)) in phases.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(phase_bar.min.x + i as f32 * pw + 6.0, phase_bar.min.y + 6.0),
                Vec2::new(pw - 12.0, 32.0),
            );
            if ui
                .interact(r, ui.id().with(("ph", i)), Sense::click())
                .clicked()
            {
                self.phase = *ph;
            }
            let active = self.phase == *ph;
            ui.painter().rect_filled(
                r,
                CornerRadius::same(16),
                if active {
                    Colors::PANEL2
                } else {
                    Color32::TRANSPARENT
                },
            );
            ui.painter().rect_stroke(
                r,
                CornerRadius::same(16),
                Stroke::new(1.0_f32, if active { Colors::ACCENT } else { Colors::LINE }),
                StrokeKind::Middle,
            );
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                *lab,
                FontId::proportional(12.0),
                if active { Colors::TEXT } else { Colors::MUTED },
            );
        }
        let pitch = Rect::from_min_max(
            Pos2::new(full.min.x + 12.0, phase_bar.max.y + 8.0),
            Pos2::new(full.max.x - 12.0, full.max.y - 280.0),
        );
        Self::paint_week_pitch(ui, pitch, true, self.phase);
        let drawer = Rect::from_min_size(
            Pos2::new(full.min.x, full.max.y - 272.0),
            Vec2::new(full.width(), 272.0),
        );
        ui.painter().rect_filled(
            drawer,
            CornerRadius {
                nw: 22,
                ne: 22,
                sw: 0,
                se: 0,
            },
            Colors::PANEL,
        );
        ui.painter().rect_filled(
            Rect::from_center_size(
                Pos2::new(drawer.center().x, drawer.min.y + 12.0),
                Vec2::new(40.0, 5.0),
            ),
            CornerRadius::same(3),
            Colors::LINE,
        );
        let tabs = ["Giornata", "Rosa", "Posta", "Prossima", "Istruzioni"];
        let mut tx = drawer.min.x + 12.0;
        for (i, lab) in tabs.iter().enumerate() {
            let tw = lab.len() as f32 * 7.2 + 22.0;
            let tr = Rect::from_min_size(Pos2::new(tx, drawer.min.y + 28.0), Vec2::new(tw, 36.0));
            let active = i == 0;
            ui.painter().rect_filled(
                tr,
                CornerRadius::same(18),
                if active {
                    Colors::PANEL2
                } else {
                    Color32::TRANSPARENT
                },
            );
            ui.painter().rect_stroke(
                tr,
                CornerRadius::same(18),
                Stroke::new(1.0_f32, if active { Colors::ACCENT } else { Colors::LINE }),
                StrokeKind::Middle,
            );
            ui.painter().text(
                tr.center(),
                Align2::CENTER_CENTER,
                *lab,
                FontId::proportional(11.5),
                Colors::TEXT,
            );
            tx += tw + 6.0;
        }
        let body = Rect::from_min_max(
            Pos2::new(drawer.min.x + 16.0, drawer.min.y + 72.0),
            drawer.max - Vec2::new(16.0, 12.0),
        );
        ui.painter().text(
            body.min,
            Align2::LEFT_TOP,
            "Giovedì · oggi",
            FontId::proportional(16.0),
            Colors::TEXT,
        );
        let adv = Rect::from_min_size(
            Pos2::new(body.max.x - 110.0, body.min.y),
            Vec2::new(100.0, 34.0),
        );
        if ui
            .interact(adv, ui.id().with("adv"), Sense::click())
            .clicked()
        {
            self.advance();
        }
        ui.painter()
            .rect_filled(adv, CornerRadius::same(8), Colors::ACCENT);
        ui.painter().text(
            adv.center(),
            Align2::CENTER_CENTER,
            "Continua",
            FontId::proportional(12.0),
            Color32::from_rgb(0x1A, 0x12, 0x06),
        );
        let rows = [
            (
                "10:00",
                "Video · Real Valcastello",
                "Blocco basso, ampiezza stretta.",
            ),
            (
                "11:00",
                "Training · out of possession",
                "Pressione sul loro terzino.",
            ),
            ("15:00", "Medical staff", "Home 6 è stanco."),
        ];
        let mut y = body.min.y + 44.0;
        for (h, t, d) in rows {
            ui.painter().text(
                Pos2::new(body.min.x, y),
                Align2::LEFT_TOP,
                h,
                FontId::monospace(11.0),
                Colors::MUTED,
            );
            ui.painter().text(
                Pos2::new(body.min.x + 52.0, y),
                Align2::LEFT_TOP,
                t,
                FontId::proportional(13.0),
                Colors::TEXT,
            );
            ui.painter().text(
                Pos2::new(body.min.x + 52.0, y + 18.0),
                Align2::LEFT_TOP,
                d,
                FontId::proportional(11.0),
                Colors::MUTED,
            );
            y += 48.0;
        }
        self.top_bar_a(ui, top);
    }

    /// The landscape match (decision BP): the same shell as the week. The
    /// bar on top is the score and the minute, the black rail holds the
    /// match's pages, the pitch is the page.
    /// The bar during the match: out to the week, the minute, the score,
    /// the speed and play/pause. It takes the calendar's place (BP).
    fn bar_partita(&mut self, ui: &egui::Ui, top: Rect) {
        const TOUCH: f32 = 48.0;
        let mx = self.m;
        let k = mx.text;
        let bar_ink = Colors::CLUB_FG;
        ui.painter().text(
            Pos2::new(top.min.x + 16.0, top.center().y),
            Align2::LEFT_CENTER,
            format!(
                "{}' · {}",
                self.minute(),
                if self.match_view.is_second_half() {
                    "second half"
                } else {
                    "first half"
                }
            ),
            fp(k, 14.0),
            bar_ink,
        );
        let (home, away) = self.match_view.score();
        let cx = top.center().x;
        ui.painter().text(
            Pos2::new(cx, top.center().y),
            Align2::CENTER_CENTER,
            format!("{home} – {away}"),
            fm(k, 22.0),
            bar_ink,
        );
        for (x, name, colour, right) in [
            (cx - 60.0, "Home".to_string(), Colors::HOME, true),
            (cx + 60.0, "Away".to_string(), Colors::AWAY, false),
        ] {
            let align = if right {
                Align2::RIGHT_CENTER
            } else {
                Align2::LEFT_CENTER
            };
            ui.painter().text(
                Pos2::new(x, top.center().y),
                align,
                name,
                fp(k, 14.0),
                bar_ink,
            );
            let dot_x = if right { x + 9.0 } else { x - 9.0 };
            ui.painter().rect_filled(
                Rect::from_center_size(Pos2::new(dot_x, top.center().y), Vec2::splat(8.0)),
                CornerRadius::same(2),
                colour,
            );
        }
        let play = Rect::from_min_size(
            Pos2::new(top.max.x - TOUCH - 8.0, top.min.y + (mx.bar - TOUCH) / 2.0),
            Vec2::splat(TOUCH),
        );
        let speed = Rect::from_min_size(
            Pos2::new(play.min.x - 64.0, play.min.y),
            Vec2::new(58.0, TOUCH),
        );
        // At the final whistle the bench is left: the only way out of a
        // match is its end, as for a coach.
        if self.match_view.is_finished() {
            let done = Rect::from_min_max(Pos2::new(speed.min.x, play.min.y), play.max);
            if ui
                .interact(done, ui.id().with("cdone"), Sense::click())
                .clicked()
            {
                self.scenario = Scenario::Settimana;
                self.open_room(Room::Tattica);
            }
            ui.painter()
                .rect_filled(done, CornerRadius::same(12), Colors::ACCENT);
            ui.painter().text(
                done.center(),
                Align2::CENTER_CENTER,
                "Full time ›",
                fp(k, 14.0),
                Colors::HOME_TXT,
            );
            return;
        }
        if ui
            .interact(play, ui.id().with("cplay"), Sense::click())
            .clicked()
        {
            self.match_view.toggle();
        }
        if ui
            .interact(speed, ui.id().with("cspeed"), Sense::click())
            .clicked()
        {
            self.match_view.cycle_speed();
        }
        for r in [play, speed] {
            ui.painter().rect_filled(
                r,
                CornerRadius::same(12),
                Color32::from_rgba_unmultiplied(242, 230, 208, 30),
            );
        }
        // Drawn, not a glyph: every font has these shapes.
        let c = play.center();
        if self.match_view.is_playing() {
            for dx in [-5.0, 5.0] {
                ui.painter().rect_filled(
                    Rect::from_center_size(c + Vec2::new(dx, 0.0), Vec2::new(4.0, 16.0)),
                    CornerRadius::same(1),
                    bar_ink,
                );
            }
        } else {
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    c + Vec2::new(-5.0, -9.0),
                    c + Vec2::new(9.0, 0.0),
                    c + Vec2::new(-5.0, 9.0),
                ],
                bar_ink,
                Stroke::NONE,
            ));
        }
        ui.painter().text(
            speed.center(),
            Align2::CENTER_CENTER,
            format!("×{}", self.match_view.speed()),
            fp(k, 13.0),
            bar_ink,
        );
    }

    /// The pitch of the match, still, with the choice of the view: 2.5D
    /// from the bench or from above.
    fn page_campo(&mut self, ui: &mut egui::Ui, page: Rect) {
        const TOUCH: f32 = 48.0;
        let k = self.m.text;
        self.match_view
            .set_tilt(if self.view_25d { 50.0 } else { 0.0 });
        // The last two facts under the pitch: the commentary costs no page.
        let strip_h = 40.0;
        let pitch = Rect::from_min_max(page.min, Pos2::new(page.max.x, page.max.y - strip_h));
        ui.scope_builder(egui::UiBuilder::new().max_rect(pitch), |ui| {
            self.paint_pitch(ui, pitch);
        });
        let rows = self.match_view.commentary(2);
        for (i, row) in rows.iter().enumerate() {
            let goal = row.contains("GOAL");
            fit_text(
                ui.painter(),
                Pos2::new(page.min.x + 4.0, pitch.max.y + 4.0 + i as f32 * 18.0),
                row,
                fp(k, 12.5),
                if goal {
                    Colors::ACCENT
                } else if i + 1 == rows.len() {
                    Colors::TEXT
                } else {
                    Colors::MUTED
                },
                page.width() - 8.0,
            );
        }
        let seg = Rect::from_min_size(
            Pos2::new(page.max.x - 168.0, page.min.y + 6.0),
            Vec2::new(162.0, TOUCH),
        );
        ui.painter().rect_filled(
            seg,
            CornerRadius::same(12),
            Color32::from_rgba_unmultiplied(14, 17, 20, 210),
        );
        for (i, (on25, lab)) in [(true, "2.5D"), (false, "From above")].iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(seg.min.x + i as f32 * 81.0, seg.min.y),
                Vec2::new(81.0, TOUCH),
            )
            .shrink(4.0);
            if ui
                .interact(r, ui.id().with(("cview", i)), Sense::click())
                .clicked()
            {
                self.view_25d = *on25;
            }
            let active = self.view_25d == *on25;
            if active {
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(9),
                    Stroke::new(1.5_f32, Colors::ACCENT),
                    StrokeKind::Inside,
                );
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                *lab,
                fp(k, 12.5),
                if active { Colors::TEXT } else { Colors::MUTED },
            );
        }
    }

    /// The match's statistics, counted up to the playhead, and the vice's
    /// reading of them in words: the numbers are facts (plane B), the
    /// reading is his.
    #[allow(clippy::many_single_char_names)]
    fn page_statistiche(&mut self, ui: &egui::Ui, page: Rect) {
        let k = self.m.text;
        let st = self.match_view.stats();
        let (h, a) = (st.home, st.away);
        let p = ui.painter();
        let split = page.min.x + page.width() * 0.6;
        let left = Rect::from_min_max(page.min, Pos2::new(split - 6.0, page.max.y));
        let right = Rect::from_min_max(Pos2::new(split + 6.0, page.min.y), page.max);
        p.rect_filled(left, CornerRadius::same(12), Colors::PANEL);
        p.rect_filled(right, CornerRadius::same(12), Colors::PANEL);

        // The rows: home on the left, away on the right, the bar between.
        let poss = h.possession_share(&a);
        let acc = |s: &ds_gui_view::SideStats| {
            s.pass_accuracy()
                .map_or_else(|| "–".to_string(), |v| format!("{v}%"))
        };
        let rows: [(&str, String, String, f32); 7] = [
            (
                "Possession",
                format!("{poss}%"),
                format!("{}%", 100 - poss),
                poss as f32 / 100.0,
            ),
            (
                "Shots",
                h.shots.to_string(),
                a.shots.to_string(),
                share(h.shots, a.shots),
            ),
            (
                "On target",
                h.on_target.to_string(),
                a.on_target.to_string(),
                share(h.on_target, a.on_target),
            ),
            (
                "Passes completed",
                acc(&h),
                acc(&a),
                share(h.passes_complete, a.passes_complete),
            ),
            (
                "Tackles",
                h.tackles.to_string(),
                a.tackles.to_string(),
                share(h.tackles, a.tackles),
            ),
            (
                "Interceptions",
                h.interceptions.to_string(),
                a.interceptions.to_string(),
                share(h.interceptions, a.interceptions),
            ),
            (
                "Corners",
                h.corners.to_string(),
                a.corners.to_string(),
                share(h.corners, a.corners),
            ),
        ];
        let inner = left.shrink(14.0);
        let row_h = (inner.height() / rows.len() as f32).min(44.0);
        for (i, (label, hv, av, frac)) in rows.iter().enumerate() {
            let y = inner.min.y + i as f32 * row_h;
            // The side ahead in a count stands out; the other steps back.
            let (hs, as_) = if *frac > 0.5 {
                (17.0, 13.5)
            } else if *frac < 0.5 {
                (13.5, 17.0)
            } else {
                (15.0, 15.0)
            };
            let dim = |c: Color32, lead: bool| if lead { c } else { c.gamma_multiply(0.6) };
            p.text(
                Pos2::new(inner.min.x, y),
                Align2::LEFT_TOP,
                hv,
                fm(k, hs),
                dim(Colors::HOME, *frac >= 0.5),
            );
            p.text(
                Pos2::new(inner.center().x, y + 4.0),
                Align2::CENTER_TOP,
                *label,
                fp(k, 11.5),
                Colors::MUTED,
            );
            p.text(
                Pos2::new(inner.max.x, y),
                Align2::RIGHT_TOP,
                av,
                fm(k, as_),
                dim(Colors::AWAY, *frac <= 0.5),
            );
            let bar = Rect::from_min_size(
                Pos2::new(inner.min.x, y + 24.0),
                Vec2::new(inner.width(), 6.0),
            );
            p.rect_filled(
                bar,
                CornerRadius::same(3),
                Colors::AWAY.gamma_multiply(0.85),
            );
            p.rect_filled(
                Rect::from_min_size(
                    bar.min,
                    Vec2::new(bar.width() * frac.clamp(0.0, 1.0), bar.height()),
                ),
                CornerRadius::same(3),
                Colors::HOME,
            );
        }

        // The assistant's reading, and what it suggests: a tap opens the
        // page where it can be done.
        let r = right.shrink(14.0);
        p.text(
            r.min,
            Align2::LEFT_TOP,
            "THE ASSISTANT'S READING",
            fp(k, 10.5),
            Colors::MUTED,
        );
        let mut y = r.min.y + 24.0;
        let mut go = None;
        for (line, to) in reading(self.minute(), &h, &a) {
            let colour = if to.is_some() {
                Colors::ACCENT
            } else {
                Colors::TEXT
            };
            let galley = p.layout(line, fp(k, 13.5), colour, r.width());
            let height = galley.size().y;
            if y + height > r.max.y {
                break;
            }
            let at = Rect::from_min_size(Pos2::new(r.min.x, y), galley.size());
            p.galley(at.min, galley, colour);
            if let Some(page) = to {
                let hit = at.expand2(Vec2::new(0.0, (48.0 - height).max(0.0) / 2.0));
                if ui
                    .interact(hit, ui.id().with(("cread", y as i32)), Sense::click())
                    .clicked()
                {
                    go = Some(page);
                }
            }
            y += height + 10.0;
        }
        if let Some(page) = go {
            self.open_page(page);
        }
    }

    /// The substitutions: the men on the pitch with how tired they look,
    /// the bench, and the order. It reaches the pitch at the next stoppage
    /// (Law 3); five at most.
    #[allow(clippy::many_single_char_names)]
    fn page_subs(&mut self, ui: &egui::Ui, page: Rect) {
        const TOUCH: f32 = 48.0;
        let k = self.m.text;
        let on = self.match_view.home_on_pitch();
        let bench = self.match_view.home_bench();
        let pending = self.match_view.pending_subs();
        let used = self.match_view.subs_used();
        let foot = Rect::from_min_max(Pos2::new(page.min.x, page.max.y - TOUCH), page.max);
        let body = Rect::from_min_max(page.min, Pos2::new(page.max.x, foot.min.y - 8.0));
        let split = body.min.x + body.width() * 0.64;
        let left = Rect::from_min_max(body.min, Pos2::new(split - 5.0, body.max.y));
        let right = Rect::from_min_max(Pos2::new(split + 5.0, body.min.y), body.max);
        let p = ui.painter();
        for r in [left, right] {
            p.rect_filled(r, CornerRadius::same(12), Colors::PANEL);
        }
        let mut pick_out = None;
        let mut pick_in = None;
        let row = |ui: &egui::Ui,
                   area: Rect,
                   i: usize,
                   man: &ds_gui_view::Man,
                   chosen: bool,
                   note: (&str, Color32),
                   salt: &str|
         -> bool {
            // As many columns as the rows need: eleven men fit without a
            // scroll.
            let per_col = (((area.height() - 30.0) / 30.0).floor() as usize).max(1);
            let (col, line) = (i / per_col, i % per_col);
            let cols = if salt == "csout" { 2.0 } else { 1.0 };
            let cw = (area.width() - 12.0) / cols;
            let r = Rect::from_min_size(
                Pos2::new(
                    area.min.x + 6.0 + col as f32 * cw,
                    area.min.y + 26.0 + line as f32 * 30.0,
                ),
                Vec2::new(cw - 4.0, 28.0),
            );
            if r.max.y > area.max.y || r.max.x > area.max.x + 1.0 {
                return false;
            }
            let p = ui.painter();
            if chosen {
                p.rect_filled(r, CornerRadius::same(6), Colors::PANEL2);
                p.rect_stroke(
                    r,
                    CornerRadius::same(6),
                    Stroke::new(1.5_f32, Colors::ACCENT),
                    StrokeKind::Inside,
                );
            }
            p.text(
                Pos2::new(r.min.x + 8.0, r.center().y),
                Align2::LEFT_CENTER,
                man.number.to_string(),
                fm(k, 12.5),
                Colors::ACCENT,
            );
            fit_text(
                p,
                Pos2::new(r.min.x + 34.0, r.min.y + 6.0),
                &man.name,
                fp(k, 13.0),
                Colors::TEXT,
                r.width() - 120.0,
            );
            p.text(
                Pos2::new(r.max.x - 8.0, r.center().y),
                Align2::RIGHT_CENTER,
                note.0,
                fp(k, 11.5),
                note.1,
            );
            ui.interact(r, ui.id().with((salt, i)), Sense::click())
                .clicked()
        };
        p.text(
            Pos2::new(left.min.x + 12.0, left.min.y + 8.0),
            Align2::LEFT_TOP,
            "ON THE PITCH",
            fp(k, 10.5),
            Colors::MUTED,
        );
        for (i, man) in on.iter().enumerate() {
            let going = pending.iter().any(|(o, _)| *o == man.id);
            let note = if going {
                ("coming off", Colors::ACCENT)
            } else {
                tiredness(man.fatigue_milli)
            };
            if row(
                ui,
                left,
                i,
                man,
                self.sub_out == Some(man.id),
                note,
                "csout",
            ) && !going
            {
                pick_out = Some(man.id);
            }
        }
        p.text(
            Pos2::new(right.min.x + 12.0, right.min.y + 8.0),
            Align2::LEFT_TOP,
            "BENCH",
            fp(k, 10.5),
            Colors::MUTED,
        );
        for (i, man) in bench.iter().enumerate() {
            let role = role_name(&man.role).to_string();
            if row(
                ui,
                right,
                i,
                man,
                self.sub_in == Some(man.id),
                (&role, Colors::MUTED),
                "csin",
            ) {
                pick_in = Some(man.id);
            }
        }
        if let Some(id) = pick_out {
            self.sub_out = if self.sub_out == Some(id) {
                None
            } else {
                Some(id)
            };
        }
        if let Some(id) = pick_in {
            self.sub_in = if self.sub_in == Some(id) {
                None
            } else {
                Some(id)
            };
        }

        // The foot: what is used and waiting, and the order.
        let p = ui.painter();
        let waiting = if pending.is_empty() {
            String::new()
        } else {
            format!(" · {} waiting for a stoppage", pending.len())
        };
        p.text(
            Pos2::new(foot.min.x + 4.0, foot.center().y),
            Align2::LEFT_CENTER,
            format!(
                "Substitutions {used} of {}{waiting}",
                ds_model::MAX_SUBSTITUTIONS
            ),
            fp(k, 13.0),
            Colors::MUTED,
        );
        let go = Rect::from_min_max(Pos2::new(foot.max.x - 220.0, foot.min.y), foot.max);
        let ready = self.sub_out.is_some()
            && self.sub_in.is_some()
            && used < ds_model::MAX_SUBSTITUTIONS
            && !self.match_view.is_finished();
        p.rect_filled(
            go,
            CornerRadius::same(12),
            if ready { Colors::ACCENT } else { Colors::PANEL },
        );
        p.text(
            go.center(),
            Align2::CENTER_CENTER,
            "Make the substitution",
            fp(k, 14.0),
            if ready {
                Colors::HOME_TXT
            } else {
                Colors::MUTED
            },
        );
        if ready
            && ui
                .interact(go, ui.id().with("csgo"), Sense::click())
                .clicked()
        {
            if let (Some(outgoing), Some(incoming)) = (self.sub_out.take(), self.sub_in.take()) {
                self.match_view
                    .give(ds_model::Order::Substitute { outgoing, incoming });
            }
        }
    }

    /// The instructions the engine takes (ADR-059 §6): the two quick ones
    /// and the two transition choices. Each is an order at the playhead.
    fn page_istruzioni(&mut self, ui: &egui::Ui, page: Rect) {
        use ds_model::{OnLoss, OnWin, Order, Quick};
        const TOUCH: f32 = 48.0;
        let k = self.m.text;
        let p = ui.painter();
        p.rect_filled(page, CornerRadius::same(12), Colors::PANEL);
        let inner = page.shrink(12.0);
        // The state now: the last order of each kind.
        let orders = self.match_view.orders();
        let quick_on = |q: Quick| {
            orders
                .iter()
                .rev()
                .find_map(|i| match i.order {
                    Order::Quick { quick, on } if quick == q => Some(on),
                    _ => None,
                })
                .unwrap_or(false)
        };
        let (lost, won) = orders
            .iter()
            .rev()
            .find_map(|i| match i.order {
                Order::Transitions { lost, won } => Some((lost, won)),
                _ => None,
            })
            .unwrap_or_default();
        let mut give = None;
        let mut y = inner.min.y;
        let section = |p: &egui::Painter, y: &mut f32, title: &str| {
            p.text(
                Pos2::new(inner.min.x, *y),
                Align2::LEFT_TOP,
                title,
                fp(k, 10.5),
                Colors::MUTED,
            );
            *y += 18.0;
        };
        section(p, &mut y, "QUICK INSTRUCTIONS");
        let quicks = [
            (Quick::MorePressing, "More pressing"),
            (Quick::EveryoneForward, "Everyone forward"),
        ];
        let w2 = (inner.width() - 10.0) / 2.0;
        for (i, (q, lab)) in quicks.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(inner.min.x + i as f32 * (w2 + 10.0), y),
                Vec2::new(w2, TOUCH),
            );
            let now = quick_on(*q);
            p.rect_filled(
                r,
                CornerRadius::same(10),
                if now { Colors::ACCENT } else { Colors::PANEL2 },
            );
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                *lab,
                fp(k, 13.5),
                if now { Colors::HOME_TXT } else { Colors::TEXT },
            );
            if ui
                .interact(r, ui.id().with(("cqk", i)), Sense::click())
                .clicked()
            {
                give = Some(Order::Quick {
                    quick: *q,
                    on: !now,
                });
            }
        }
        y += TOUCH + 14.0;
        let w3 = (inner.width() - 20.0) / 3.0;
        section(p, &mut y, "WHEN WE LOSE THE BALL");
        let losses = [
            (OnLoss::Shape, "Take shape"),
            (OnLoss::CounterPress, "Counter-press"),
            (OnLoss::DropBack, "Drop back"),
        ];
        for (i, (v, lab)) in losses.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(inner.min.x + i as f32 * (w3 + 10.0), y),
                Vec2::new(w3, TOUCH),
            );
            let now = lost == *v;
            p.rect_filled(
                r,
                CornerRadius::same(10),
                if now { Colors::ACCENT } else { Colors::PANEL2 },
            );
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                *lab,
                fp(k, 13.5),
                if now { Colors::HOME_TXT } else { Colors::TEXT },
            );
            if !now
                && ui
                    .interact(r, ui.id().with(("cql", i)), Sense::click())
                    .clicked()
            {
                give = Some(Order::Transitions { lost: *v, won });
            }
        }
        y += TOUCH + 14.0;
        section(p, &mut y, "WHEN WE WIN THE BALL");
        let wins = [
            (OnWin::Shape, "Take shape"),
            (OnWin::Counter, "Counter-attack"),
            (OnWin::Keep, "Keep the ball"),
        ];
        for (i, (v, lab)) in wins.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(inner.min.x + i as f32 * (w3 + 10.0), y),
                Vec2::new(w3, TOUCH),
            );
            let now = won == *v;
            p.rect_filled(
                r,
                CornerRadius::same(10),
                if now { Colors::ACCENT } else { Colors::PANEL2 },
            );
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                *lab,
                fp(k, 13.5),
                if now { Colors::HOME_TXT } else { Colors::TEXT },
            );
            if !now
                && ui
                    .interact(r, ui.id().with(("cqw", i)), Sense::click())
                    .clicked()
            {
                give = Some(Order::Transitions { lost, won: *v });
            }
        }
        if let Some(order) = give {
            if !self.match_view.is_finished() {
                self.match_view.give(order);
            }
        }
    }

    /// The landscape week (Android C): one 52 px bar with the week and
    /// Continua, a rail of three real panels, the board with the vice's
    /// eleven by shirt number, the phases as 48 px targets.
    fn paint_shell(&mut self, ui: &mut egui::Ui, full: Rect) {
        const TOUCH: f32 = 48.0;
        let mx = self.m;
        let (k, bar_h, rail_w) = (mx.text, mx.bar, mx.rail);
        let (bar_bg, bar_ink) = (Colors::CLUB_BG, Colors::CLUB_FG);
        let today = self.career.as_ref().map_or(0, Career::day);
        let next = self.career.as_ref().and_then(Career::next_fixture);
        let to_match = next.as_ref().map(|f| f.day.saturating_sub(today));

        let top = Rect::from_min_size(full.min, Vec2::new(full.width(), bar_h));
        if self.scenario == Scenario::Partita {
            // During the match the score takes the calendar's place.
            self.bar_partita(ui, top);
        } else {
            // 1. The bar: the week, today and the match day, and Continua.
            ui.painter().rect_filled(top, CornerRadius::ZERO, bar_bg);
            let week_title = next.as_ref().map_or_else(
                || "Week".to_string(),
                |f| format!("Matchday {}", f.matchday + 1),
            );
            ui.painter().text(
                Pos2::new(top.min.x + 14.0, top.min.y + 16.0),
                Align2::LEFT_CENTER,
                week_title,
                fp(k, 14.0),
                bar_ink,
            );
            ui.painter().text(
                Pos2::new(top.min.x + 14.0, top.min.y + 35.0),
                Align2::LEFT_CENTER,
                match to_match {
                    Some(0) => "match day".to_string(),
                    Some(1) => "match tomorrow".to_string(),
                    Some(n) => format!("{n} days to the match"),
                    None => "no match scheduled".to_string(),
                },
                fp(k, 11.0),
                bar_ink.gamma_multiply(0.8),
            );
            // The strip is the next seven days of the career, from today: the
            // engine has no weekdays yet, so the days say how far they are.
            let match_day = next.as_ref().map_or(u32::MAX, |f| f.day);
            let adv_w = 132.0;
            let strip = Rect::from_min_max(
                Pos2::new(top.min.x + 168.0, top.min.y + 4.0),
                Pos2::new(top.max.x - adv_w - 16.0, top.max.y - 4.0),
            );
            // A small screen (an older phone, 640 dp wide) shows five days, so
            // every chip stays a 48 px target.
            let shown: u32 = if strip.width() / 7.0 < 56.0 {
                5
            } else {
                mx.days
            };
            let dw = strip.width() / shown as f32;
            for i in 0..shown {
                let day = i64::from(today + i);
                let name = match i {
                    0 => "today".to_string(),
                    1 => "tomorrow".to_string(),
                    n => format!("in {n}"),
                };
                let r = Rect::from_min_size(
                    Pos2::new(strip.min.x + i as f32 * dw + 2.0, strip.min.y),
                    Vec2::new(dw - 4.0, strip.height()),
                );
                let is_today = day == i64::from(today);
                let is_match = day == i64::from(match_day);
                let is_seen = day == i64::from(self.view_day.max(0) as u32);
                if ui
                    .interact(r, ui.id().with(("cday", i)), Sense::click())
                    .clicked()
                {
                    self.view_day = day as i32;
                    self.open_page(Page::Giornata);
                }
                let chip = if is_today {
                    bar_ink
                } else if is_seen {
                    Color32::from_rgba_unmultiplied(242, 230, 208, 40)
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().rect_filled(r, CornerRadius::same(10), chip);
                if is_seen && !is_today {
                    ui.painter().rect_stroke(
                        r,
                        CornerRadius::same(10),
                        Stroke::new(1.5_f32, bar_ink),
                        StrokeKind::Inside,
                    );
                }
                let ink = if is_today { bar_bg } else { bar_ink };
                ui.painter().text(
                    Pos2::new(r.center().x, r.min.y + 13.0),
                    Align2::CENTER_CENTER,
                    name,
                    fp(k, 12.5),
                    ink,
                );
                ui.painter().text(
                    Pos2::new(r.center().x, r.min.y + 30.0),
                    Align2::CENTER_CENTER,
                    if is_match {
                        "match".to_string()
                    } else {
                        format!("day {day}")
                    },
                    fp(k, 11.5),
                    if is_match && !is_today {
                        Colors::ACCENT
                    } else {
                        ink
                    },
                );
            }
            let adv = Rect::from_min_size(
                Pos2::new(top.max.x - adv_w - 8.0, top.min.y + 4.0),
                Vec2::new(adv_w, TOUCH - 4.0),
            );
            let match_today = to_match == Some(0);
            if ui
                .interact(adv, ui.id().with("cadv"), Sense::click())
                .clicked()
            {
                if match_today {
                    self.scenario = Scenario::Partita;
                    self.match_view.toggle_to(true);
                    self.open_room(Room::Partita);
                } else {
                    self.advance();
                }
            }
            ui.painter()
                .rect_filled(adv, CornerRadius::same(12), Colors::ACCENT);
            ui.painter().text(
                adv.center(),
                Align2::CENTER_CENTER,
                if match_today {
                    "To the match ›"
                } else {
                    "Continue ›"
                },
                fp(k, 15.0),
                Colors::HOME_TXT,
            );
        }

        // 2. The rail: black, fixed, the rooms the seat may enter.
        let body = Rect::from_min_max(Pos2::new(full.min.x, top.max.y), full.max);
        let rail = Rect::from_min_max(body.min, Pos2::new(body.min.x + rail_w, body.max.y));
        ui.painter()
            .rect_filled(rail, CornerRadius::ZERO, Colors::RAIL);
        let unread = self.unread();
        // Six rooms must fit 360 dp of height: the items shrink to 48 px,
        // never below.
        let rooms = Room::of_seat(Seat::Allenatore, self.scenario == Scenario::Partita);
        let item = ((rail.height() - 8.0) / 6.0 - 6.0).clamp(48.0, mx.item_max);
        for (i, room) in rooms.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(rail.min.x + 6.0, rail.min.y + 8.0 + i as f32 * (item + 6.0)),
                Vec2::new(rail_w - 12.0, item),
            );
            if ui
                .interact(r, ui.id().with(("croom", i)), Sense::click())
                .clicked()
            {
                self.open_room(*room);
                if *room == Room::Oggi {
                    self.view_day = i32::try_from(today).unwrap_or(0);
                }
            }
            let active = self.room == *room;
            if active {
                ui.painter()
                    .rect_filled(r, CornerRadius::same(10), Colors::PANEL);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(rail.min.x, r.min.y + 10.0),
                        Vec2::new(3.0, r.height() - 20.0),
                    ),
                    CornerRadius::same(2),
                    Colors::ACCENT,
                );
            }
            let color = if active {
                Colors::ACCENT
            } else {
                Colors::MUTED
            };
            let icon_at = Pos2::new(r.center().x, r.min.y + item * 0.4);
            draw_rail_icon(
                ui,
                Rect::from_center_size(icon_at, Vec2::splat(40.0)),
                room.icon(),
                color,
            );
            if *room == Room::Oggi && unread > 0 {
                badge(ui.painter(), icon_at + Vec2::new(13.0, -10.0), unread);
            }
            ui.painter().text(
                Pos2::new(r.center().x, r.max.y - 8.0),
                Align2::CENTER_CENTER,
                room.label(),
                fp(k, 11.0),
                color,
            );
        }

        // 3. The rest: the room's pages as tabs, then the page.
        let area = Rect::from_min_max(Pos2::new(rail.max.x, body.min.y), body.max).shrink(10.0);
        let pages = self.room.pages();
        // A room with one page has no tab row: the rail already names it.
        let tab_h = if pages.len() > 1 { 40.0 } else { 0.0 };
        let tabs = Rect::from_min_size(area.min, Vec2::new(area.width(), tab_h));
        let mut x = tabs.min.x;
        for (i, pg) in pages.iter().enumerate().filter(|_| pages.len() > 1) {
            let font = fp(k, 14.0);
            let w = ui
                .painter()
                .layout_no_wrap(pg.label().to_string(), font.clone(), Colors::TEXT)
                .size()
                .x
                + 32.0;
            let r = Rect::from_min_size(Pos2::new(x, tabs.min.y), Vec2::new(w, 40.0));
            x += w + 6.0;
            if ui
                .interact(r, ui.id().with(("cpage", i)), Sense::click())
                .clicked()
            {
                self.open_page(*pg);
            }
            let on = self.page == *pg;
            if on {
                ui.painter()
                    .rect_filled(r, CornerRadius::same(10), Colors::PANEL2);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(r.min.x + 12.0, r.max.y - 3.0),
                        Vec2::new(w - 24.0, 2.5),
                    ),
                    CornerRadius::same(1),
                    Colors::ACCENT,
                );
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                pg.label(),
                font,
                if on { Colors::TEXT } else { Colors::MUTED },
            );
            if *pg == Page::Posta && unread > 0 {
                badge(
                    ui.painter(),
                    Pos2::new(r.max.x - 8.0, r.min.y + 9.0),
                    unread,
                );
            }
        }
        let page = Rect::from_min_max(
            Pos2::new(area.min.x, tabs.max.y + if tab_h > 0.0 { 8.0 } else { 0.0 }),
            area.max,
        );
        match self.page {
            Page::Campo => self.page_campo(ui, page),
            Page::Statistiche => self.page_statistiche(ui, page),
            Page::Cambi => self.page_subs(ui, page),
            Page::Istruzioni => self.page_istruzioni(ui, page),
            Page::Giornata => self.page_giornata(ui, page, today),
            Page::Posta => self.page_posta(ui, page),
            Page::Lavagna => self.page_tattica(ui, page),
            Page::Rosa => self.page_rosa(ui, page),
            Page::Classifica => self.page_classifica(ui, page),
            Page::Calendario => self.page_calendario(ui, page, today),
        }
    }

    /// Opens a room on the page last seen in it.
    fn open_room(&mut self, room: Room) {
        self.room = room;
        let last = self.last_page[room as usize];
        self.open_page(last);
    }

    /// Opens a page and remembers it for its room; the post read is read.
    fn open_page(&mut self, page: Page) {
        // A page opened from elsewhere (the post) takes its own room.
        if !self.room.pages().contains(&page) {
            self.room = page.room();
        }
        self.page = page;
        self.last_page[self.room as usize] = page;
        if page == Page::Posta {
            self.post_read = self.post().len();
        }
    }

    /// The post not yet opened.
    fn unread(&self) -> usize {
        self.post().len().saturating_sub(self.post_read)
    }

    /// The post: the career's agenda (ADR-129) as the phone tells it, the
    /// club's news oldest first, then the decision still open on top of
    /// the newest; each with the page it leads to (the post routes the
    /// work). The news is the career's, not read again here (ADR-061).
    fn post(&self) -> Vec<Message> {
        let Some(c) = self.career.as_ref() else {
            return Vec::new();
        };
        let clubs = c.clubs();
        let squad = c.squad();
        let club = |id: u32| {
            clubs
                .get(id as usize)
                .map_or("?", |cl| cl.name.as_str())
                .to_string()
        };
        let man = |id: u32| {
            squad
                .iter()
                .find(|m| m.id == id)
                .map_or_else(|| format!("no. {id}"), |m| m.name.clone())
        };
        let mut out: Vec<Message> = c
            .news()
            .into_iter()
            .map(|n| match n {
                News::Result(f) => {
                    let (hg, ag) = f.score.unwrap_or((0, 0));
                    Message {
                        day: f.day,
                        title: format!("{} {hg} – {ag} {}", club(f.home), club(f.away)),
                        detail: "The result and the updated table.".to_string(),
                        to: Page::Calendario,
                    }
                }
                News::Injury {
                    day,
                    player,
                    back_on,
                } => Message {
                    day,
                    title: format!("Injury: {}", man(player)),
                    detail: format!("The medical staff keep him out until day {back_on}."),
                    to: Page::Rosa,
                },
                News::Ban {
                    day,
                    player,
                    matches,
                } => Message {
                    day,
                    title: format!("Suspension: {}", man(player)),
                    detail: format!("He misses {matches} matches."),
                    to: Page::Rosa,
                },
            })
            .collect();
        for d in c.agenda().open {
            match d {
                Decision::Lineup { fixture, left, .. } => {
                    let out_men: Vec<String> = left
                        .iter()
                        .map(|l| {
                            let why = match l.why {
                                Absence::Banned => "banned".to_string(),
                                Absence::Injured => "injured".to_string(),
                                Absence::Rested => {
                                    format!("rested, {:.0}% tired", l.tired * 100.0)
                                }
                            };
                            format!("{} ({why})", man(l.player))
                        })
                        .collect();
                    out.push(Message {
                        day: fixture.day,
                        title: format!(
                            "Line-up by day {}: {} – {}",
                            fixture.day,
                            club(fixture.home),
                            club(fixture.away)
                        ),
                        detail: if out_men.is_empty() {
                            "The vice proposes the eleven of the last match.".to_string()
                        } else {
                            format!("The vice proposes his eleven; out: {}.", out_men.join(", "))
                        },
                        to: Page::Lavagna,
                    });
                }
            }
        }
        out
    }

    /// The board: the pitch as large as the page's height allows, and in
    /// the width the pitch leaves free, the phases and the man tapped (or
    /// the vice's plan). No strip of the page is left empty.
    fn page_tattica(&mut self, ui: &egui::Ui, page: Rect) {
        const TOUCH: f32 = 48.0;
        let k = self.m.text;
        let pitch_w = (page.height() * 105.0 / 68.0).min(page.width() - 200.0);
        let board = Rect::from_min_size(page.min, Vec2::new(pitch_w, page.height()));
        let side = Rect::from_min_max(Pos2::new(board.max.x + 10.0, page.min.y), page.max);
        let xi = self.proposal_shirts();
        if let Some(i) = Self::paint_board(ui, board, self.phase, &xi, self.picked, k) {
            self.picked = if self.picked == Some(i) {
                None
            } else {
                Some(i)
            };
        }

        // The phases, one under the other: 48 px targets.
        let phases = [
            (Phase::Con, "In possession"),
            (Phase::Trans, "Transition"),
            (Phase::Senza, "Out of possession"),
        ];
        let p = ui.painter();
        for (i, (ph, lab)) in phases.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(side.min.x, side.min.y + i as f32 * (TOUCH + 6.0)),
                Vec2::new(side.width(), TOUCH),
            );
            if ui
                .interact(r, ui.id().with(("cph", i)), Sense::click())
                .clicked()
            {
                self.phase = *ph;
            }
            let active = self.phase == *ph;
            p.rect_filled(
                r,
                CornerRadius::same(10),
                if active {
                    Colors::PANEL2
                } else {
                    Colors::PANEL
                },
            );
            if active {
                p.rect_stroke(
                    r,
                    CornerRadius::same(10),
                    Stroke::new(1.5_f32, Colors::ACCENT),
                    StrokeKind::Inside,
                );
            }
            p.text(
                Pos2::new(r.min.x + 14.0, r.center().y),
                Align2::LEFT_CENTER,
                *lab,
                fp(k, 14.0),
                if active { Colors::TEXT } else { Colors::MUTED },
            );
        }

        // Under them, the card of the man tapped, or the vice's plan.
        let card = Rect::from_min_max(
            Pos2::new(side.min.x, side.min.y + 3.0 * (TOUCH + 6.0) + 4.0),
            side.max,
        );
        p.rect_filled(card, CornerRadius::same(10), Colors::PANEL);
        let c = card.shrink(12.0);
        let picked = self.picked.and_then(|i| xi.get(i)).and_then(|(id, _)| {
            self.career
                .as_ref()?
                .squad()
                .into_iter()
                .find(|m| m.id == *id)
        });
        let lines: Vec<(String, f32, Color32)> = picked.map_or_else(
            || {
                vec![
                    ("THE ASSISTANT'S PLAN".to_string(), 10.5, Colors::MUTED),
                    ("4-4-2 · mid block".to_string(), 15.0, Colors::TEXT),
                    (
                        "His proposal for the next match.".to_string(),
                        12.0,
                        Colors::MUTED,
                    ),
                    (
                        "Tap a player for his card.".to_string(),
                        12.0,
                        Colors::MUTED,
                    ),
                ]
            },
            |m| {
                let (state, col) = condition(&m);
                vec![
                    (
                        format!("{} · {}", m.shirt, role_name(&m.role).to_uppercase()),
                        10.5,
                        Colors::MUTED,
                    ),
                    (m.name.clone(), 16.0, Colors::TEXT),
                    (
                        format!("age {} · bookings {}", m.age, m.cautions),
                        12.0,
                        Colors::MUTED,
                    ),
                    (format!("This morning: {state}"), 13.0, col),
                ]
            },
        );
        let mut y = c.min.y;
        for (text, size, col) in lines {
            if y + size + 4.0 > c.max.y {
                break;
            }
            fit_text(p, Pos2::new(c.min.x, y), &text, fp(k, size), col, c.width());
            y += fs(k, size) + 8.0;
        }
    }

    /// The shirts of the vice's eleven, in the order of the 4-4-2 grid.
    fn proposal_shirts(&self) -> Vec<(u32, u32)> {
        let Some(c) = self.career.as_ref() else {
            return Vec::new();
        };
        let squad = c.squad();
        c.proposal().map_or_else(Vec::new, |l| {
            l.places
                .iter()
                .take(11)
                .filter_map(|id| squad.iter().find(|m| m.id == *id).map(|m| (m.id, m.shirt)))
                .collect()
        })
    }

    /// The board with the eleven; returns the place tapped, if any.
    fn paint_board(
        ui: &egui::Ui,
        area: Rect,
        phase: Phase,
        xi: &[(u32, u32)],
        picked: Option<usize>,
        k: f32,
    ) -> Option<usize> {
        // The pitch keeps its proportions (105 x 68), centred in the area.
        let ratio = 105.0 / 68.0;
        let (w, h) = if area.width() / area.height() > ratio {
            (area.height() * ratio, area.height())
        } else {
            (area.width(), area.width() / ratio)
        };
        let rect = Rect::from_center_size(area.center(), Vec2::new(w, h));
        let p = ui.painter_at(area);
        p.rect_filled(
            rect,
            CornerRadius::same(6),
            Color32::from_rgb(0x14, 0x35, 0x28),
        );
        let line = Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(233, 236, 239, 100));
        let pitch = rect.shrink(8.0);
        p.rect_stroke(pitch, CornerRadius::ZERO, line, StrokeKind::Middle);
        p.line_segment(
            [
                Pos2::new(pitch.center().x, pitch.top()),
                Pos2::new(pitch.center().x, pitch.bottom()),
            ],
            line,
        );
        p.circle_stroke(pitch.center(), pitch.height() * 9.15 / 68.0, line);
        for (x0, dir) in [(pitch.left(), 1.0_f32), (pitch.right(), -1.0)] {
            let bw = pitch.width() * 16.5 / 105.0;
            let bh = pitch.height() * 40.3 / 68.0;
            let box_rect = Rect::from_min_max(
                Pos2::new(x0.min(x0 + dir * bw), pitch.center().y - bh / 2.0),
                Pos2::new(x0.max(x0 + dir * bw), pitch.center().y + bh / 2.0),
            );
            p.rect_stroke(box_rect, CornerRadius::ZERO, line, StrokeKind::Middle);
        }
        let mut tapped = None;
        for (i, (x, y)) in Self::week_pitch_positions(phase).iter().enumerate() {
            let dot = Pos2::new(
                pitch.left() + x * pitch.width(),
                pitch.top() + y * pitch.height(),
            );
            let hit = Rect::from_center_size(dot, Vec2::splat(44.0));
            if ui
                .interact(hit, ui.id().with(("ctoken", i)), Sense::click())
                .clicked()
            {
                tapped = Some(i);
            }
            let on = picked == Some(i);
            if on {
                p.circle_stroke(dot, 19.0, Stroke::new(2.0_f32, Colors::ACCENT));
            }
            p.circle_filled(dot, 15.0, Colors::HOME);
            let label = xi
                .get(i)
                .map_or_else(|| "·".to_string(), |(_, s)| s.to_string());
            p.text(
                dot,
                Align2::CENTER_CENTER,
                label,
                fp(k, 13.0),
                Colors::HOME_TXT,
            );
        }
        tapped
    }

    /// The day page: the day's appointments on the left (still the
    /// prototype's, and it says so), the next match on the right.
    #[allow(clippy::many_single_char_names)]
    fn page_giornata(&self, ui: &egui::Ui, page: Rect, today: u32) {
        let k = self.m.text;
        let p = ui.painter();
        // Piccolo: one column, the match on top and the day under it.
        let (left, right) = if self.m.preset == Preset::Piccolo {
            let cut = page.min.y + 126.0;
            (
                Rect::from_min_max(Pos2::new(page.min.x, cut + 6.0), page.max),
                Rect::from_min_max(page.min, Pos2::new(page.max.x, cut - 6.0)),
            )
        } else {
            let split = page.min.x + page.width() * 0.56;
            (
                Rect::from_min_max(page.min, Pos2::new(split - 6.0, page.max.y)),
                Rect::from_min_max(Pos2::new(split + 6.0, page.min.y), page.max),
            )
        };
        for r in [left, right] {
            p.rect_filled(r, CornerRadius::same(12), Colors::PANEL);
        }
        let lc = left.shrink(14.0);
        let seen = u32::try_from(self.view_day.max(0)).unwrap_or(0);
        let title = match seen.saturating_sub(today) {
            0 => "Today".to_string(),
            1 => "Tomorrow".to_string(),
            n => format!("In {n} days"),
        };
        p.text(lc.min, Align2::LEFT_TOP, title, fp(k, 17.0), Colors::TEXT);
        p.text(
            Pos2::new(lc.max.x, lc.min.y + 4.0),
            Align2::RIGHT_TOP,
            "schedule: preview",
            fp(k, 10.0),
            Colors::ACCENT.gamma_multiply(0.8),
        );
        let appointments = [
            (
                "10:00",
                Color32::from_rgb(0x5B, 0x8D, 0xEF),
                "Opposition video",
                "How they defend and where they break.",
            ),
            (
                "11:00",
                Color32::from_rgb(0x3E, 0x9B, 0x6B),
                "Training · out of possession",
                "The session chosen for today.",
            ),
            (
                "15:00",
                Color32::from_rgb(0x5B, 0x8D, 0xEF),
                "Medical staff",
                "Who is tired and who can play.",
            ),
            (
                "17:00",
                Color32::from_rgb(0xC9, 0x8B, 0x3E),
                "Press conference",
                "Questions on the next match.",
            ),
        ];
        let mut y = lc.min.y + 34.0;
        for (time, dot, title, detail) in appointments {
            if y + 40.0 > lc.max.y {
                break;
            }
            p.text(
                Pos2::new(lc.min.x, y + 2.0),
                Align2::LEFT_TOP,
                time,
                fm(k, 12.0),
                Colors::MUTED,
            );
            p.circle_filled(Pos2::new(lc.min.x + 54.0, y + 9.0), 4.5, dot);
            fit_text(
                p,
                Pos2::new(lc.min.x + 68.0, y),
                title,
                fp(k, 14.0),
                Colors::TEXT,
                lc.width() - 68.0,
            );
            fit_text(
                p,
                Pos2::new(lc.min.x + 68.0, y + 19.0),
                detail,
                fp(k, 11.5),
                Colors::MUTED,
                lc.width() - 68.0,
            );
            y += 50.0;
        }

        let rc = right.shrink(14.0);
        p.text(
            rc.min,
            Align2::LEFT_TOP,
            "NEXT MATCH",
            fp(k, 10.5),
            Colors::MUTED,
        );
        let (Some(c), Some(fx)) = (
            self.career.as_ref(),
            self.career.as_ref().and_then(Career::next_fixture),
        ) else {
            return;
        };
        let clubs = c.clubs();
        let name = |id: u32| {
            clubs
                .get(id as usize)
                .map_or("?", |cl| cl.name.as_str())
                .to_string()
        };
        let mut y = rc.min.y + 24.0;
        for club in [fx.home, fx.away] {
            p.rect_filled(
                Rect::from_min_size(Pos2::new(rc.min.x, y + 6.0), Vec2::splat(9.0)),
                CornerRadius::same(2),
                if club == c.club() {
                    Colors::HOME
                } else {
                    Colors::AWAY
                },
            );
            fit_text(
                p,
                Pos2::new(rc.min.x + 16.0, y),
                &name(club),
                fp(k, 17.0),
                Colors::TEXT,
                rc.width() - 16.0,
            );
            y += 26.0;
        }
        let place = if fx.home == c.club() { "home" } else { "away" };
        let when = match fx.day.saturating_sub(today) {
            0 => "today".to_string(),
            1 => "tomorrow".to_string(),
            n => format!("in {n} days"),
        };
        p.text(
            Pos2::new(rc.min.x, y + 4.0),
            Align2::LEFT_TOP,
            format!("Matchday {} · {place} · {when}", fx.matchday + 1),
            fp(k, 12.0),
            Colors::MUTED,
        );
        y += 34.0;
        if y + 40.0 > rc.max.y {
            return;
        }
        p.line_segment(
            [Pos2::new(rc.min.x, y), Pos2::new(rc.max.x, y)],
            Stroke::new(1.0_f32, Colors::LINE),
        );
        y += 12.0;
        let squad = c.squad();
        let tired = squad.iter().filter(|m| m.tired >= 0.6).count();
        let banned = squad.iter().filter(|m| m.banned).count();
        for line in [
            format!("{} players in the squad", squad.len()),
            format!("{tired} tired · {banned} suspended"),
        ] {
            p.text(
                Pos2::new(rc.min.x, y),
                Align2::LEFT_TOP,
                line,
                fp(k, 12.5),
                Colors::TEXT,
            );
            y += 20.0;
        }
    }

    /// The squad page: every man as the coach sees him (plane C words for
    /// the body), the vice's eleven first.
    fn page_rosa(&self, ui: &mut egui::Ui, page: Rect) {
        let k = self.m.text;
        let Some(c) = self.career.as_ref() else {
            return;
        };
        let xi = self.proposal_shirts();
        let mut squad = c.squad();
        squad.sort_by_key(|m| {
            (
                xi.iter().position(|(id, _)| *id == m.id).unwrap_or(99),
                m.shirt,
            )
        });
        ui.painter()
            .rect_filled(page, CornerRadius::same(12), Colors::PANEL);
        ui.scope_builder(egui::UiBuilder::new().max_rect(page.shrink(12.0)), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    egui::Grid::new("crosa")
                        .spacing([16.0, 9.0])
                        .striped(false)
                        .show(ui, |ui| {
                            for h in ["#", "PLAYER", "ROLE", "AGE", "CONDITION", "BOOKINGS"] {
                                ui.label(
                                    egui::RichText::new(h)
                                        .size(fs(k, 10.0))
                                        .color(Colors::MUTED),
                                );
                            }
                            ui.end_row();
                            for (n, m) in squad.iter().enumerate() {
                                let (state, col) = condition(m);
                                let first = n < 11;
                                ui.label(
                                    egui::RichText::new(m.shirt.to_string())
                                        .monospace()
                                        .size(fs(k, 13.0))
                                        .color(if first { Colors::ACCENT } else { Colors::MUTED }),
                                );
                                ui.label(
                                    egui::RichText::new(&m.name)
                                        .size(fs(k, 13.5))
                                        .color(Colors::TEXT),
                                );
                                ui.label(
                                    egui::RichText::new(role_name(&m.role))
                                        .size(fs(k, 12.5))
                                        .color(Colors::MUTED),
                                );
                                ui.label(
                                    egui::RichText::new(m.age.to_string())
                                        .size(fs(k, 12.5))
                                        .color(Colors::MUTED),
                                );
                                ui.label(egui::RichText::new(state).size(fs(k, 12.5)).color(col));
                                ui.label(
                                    egui::RichText::new(m.cautions.to_string())
                                        .size(fs(k, 12.5))
                                        .color(Colors::MUTED),
                                );
                                ui.end_row();
                            }
                        });
                });
        });
    }

    /// The table page (plane B), the human club marked.
    fn page_classifica(&self, ui: &mut egui::Ui, page: Rect) {
        let k = self.m.text;
        let Some(c) = self.career.as_ref() else {
            return;
        };
        let clubs = c.clubs();
        let mine = c.club();
        let table = c.table();
        ui.painter()
            .rect_filled(page, CornerRadius::same(12), Colors::PANEL);
        ui.scope_builder(egui::UiBuilder::new().max_rect(page.shrink(12.0)), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    egui::Grid::new("ctable")
                        .spacing([18.0, 8.0])
                        .show(ui, |ui| {
                            for h in ["", "CLUB", "P", "W", "D", "L", "GF", "GA", "PTS"] {
                                ui.label(
                                    egui::RichText::new(h)
                                        .size(fs(k, 10.0))
                                        .color(Colors::MUTED),
                                );
                            }
                            ui.end_row();
                            for (pos, line) in table.iter().enumerate() {
                                let col = if line.club == mine {
                                    Colors::ACCENT
                                } else {
                                    Colors::TEXT
                                };
                                let name = clubs
                                    .get(line.club as usize)
                                    .map_or("?", |cl| cl.name.as_str());
                                let r = &line.row;
                                ui.label(
                                    egui::RichText::new((pos + 1).to_string())
                                        .monospace()
                                        .size(fs(k, 12.0))
                                        .color(Colors::MUTED),
                                );
                                ui.label(egui::RichText::new(name).size(fs(k, 13.0)).color(col));
                                for v in [r.played, r.won, r.drawn, r.lost, r.scored, r.conceded] {
                                    ui.label(
                                        egui::RichText::new(v.to_string())
                                            .size(fs(k, 12.5))
                                            .color(col),
                                    );
                                }
                                ui.label(
                                    egui::RichText::new(r.points.to_string())
                                        .size(fs(k, 13.0))
                                        .strong()
                                        .color(col),
                                );
                                ui.end_row();
                            }
                        });
                });
        });
    }

    /// The post: newest first; a tap opens the page the message is about.
    fn page_posta(&mut self, ui: &mut egui::Ui, page: Rect) {
        let k = self.m.text;
        let post = self.post();
        ui.painter()
            .rect_filled(page, CornerRadius::same(12), Colors::PANEL);
        let mut go = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(page.shrink(10.0)), |ui| {
            if post.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "No messages: the season has said nothing about the club yet.",
                    )
                    .size(fs(k, 13.0))
                    .color(Colors::MUTED),
                );
            }
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    for m in post.iter().rev() {
                        let resp = egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(8, 7))
                            .corner_radius(8)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!("day {}", m.day))
                                            .monospace()
                                            .size(fs(k, 11.0))
                                            .color(Colors::MUTED),
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(&m.title)
                                                .size(fs(k, 14.0))
                                                .color(Colors::TEXT),
                                        );
                                        ui.label(
                                            egui::RichText::new(&m.detail)
                                                .size(fs(k, 11.5))
                                                .color(Colors::MUTED),
                                        );
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            go = Some(m.to);
                        }
                        ui.separator();
                    }
                });
        });
        if let Some(to) = go {
            self.open_page(to);
        }
    }

    /// The club's calendar: every match, played with its score, to come
    /// with how far it is.
    fn page_calendario(&self, ui: &mut egui::Ui, page: Rect, today: u32) {
        let k = self.m.text;
        let Some(c) = self.career.as_ref() else {
            return;
        };
        let mine = c.club();
        let clubs = c.clubs();
        let club = |id: u32| {
            clubs
                .get(id as usize)
                .map_or("?", |cl| cl.name.as_str())
                .to_string()
        };
        let fixtures: Vec<_> = c
            .fixtures()
            .into_iter()
            .filter(|f| f.home == mine || f.away == mine)
            .collect();
        ui.painter()
            .rect_filled(page, CornerRadius::same(12), Colors::PANEL);
        ui.scope_builder(egui::UiBuilder::new().max_rect(page.shrink(12.0)), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    egui::Grid::new("ccal").spacing([18.0, 8.0]).show(ui, |ui| {
                        for h in ["MATCHDAY", "", "MATCH", "RESULT"] {
                            ui.label(
                                egui::RichText::new(h)
                                    .size(fs(k, 10.0))
                                    .color(Colors::MUTED),
                            );
                        }
                        ui.end_row();
                        for f in &fixtures {
                            let next = f.score.is_none() && f.day >= today;
                            ui.label(
                                egui::RichText::new((f.matchday + 1).to_string())
                                    .monospace()
                                    .size(fs(k, 12.0))
                                    .color(Colors::MUTED),
                            );
                            ui.label(
                                egui::RichText::new(if f.home == mine { "home" } else { "away" })
                                    .size(fs(k, 11.5))
                                    .color(Colors::MUTED),
                            );
                            ui.label(
                                egui::RichText::new(format!("{} – {}", club(f.home), club(f.away)))
                                    .size(fs(k, 13.0))
                                    .color(Colors::TEXT),
                            );
                            let res = f.score.map_or_else(
                                || match f.day.saturating_sub(today) {
                                    0 => "oggi".to_string(),
                                    1 => "domani".to_string(),
                                    n => format!("tra {n} giorni"),
                                },
                                |(h, a)| format!("{h} – {a}"),
                            );
                            ui.label(egui::RichText::new(res).size(fs(k, 13.0)).color(if next {
                                Colors::ACCENT
                            } else {
                                Colors::TEXT
                            }));
                            ui.end_row();
                        }
                    });
                });
        });
    }
}

/// One side's part of a count, 0 to 1 (half when nobody has any).
fn share(home: u16, away: u16) -> f32 {
    let all = f32::from(home) + f32::from(away);
    if all == 0.0 {
        0.5
    } else {
        f32::from(home) / all
    }
}

/// What the vice reads in the numbers, in words (the facts are plane B, the
/// reading is his). Home is the human club.
fn reading(
    minute: u32,
    h: &ds_gui_view::SideStats,
    a: &ds_gui_view::SideStats,
) -> Vec<(String, Option<Page>)> {
    if minute < 5 {
        return vec![("Too early: the numbers say nothing yet.".to_string(), None)];
    }
    let mut out: Vec<(String, Option<Page>)> = Vec::new();
    let mut say = |text: String| out.push((text, None));
    let poss = h.possession_share(a);
    say(if poss >= 60 {
        format!("The ball is ours: {poss}% possession.")
    } else if poss <= 40 {
        format!("They have the ball: we are at {poss}%.")
    } else {
        "Possession is even.".to_string()
    });
    let mut suggest = None;
    if poss >= 55 && h.shots < a.shots {
        say("We keep the ball but do not get to shoot.".to_string());
        suggest = Some("› Go forward sooner: Instructions, Go long");
    } else if h.shots >= a.shots + 3 {
        say(format!("We shoot more ({} to {}).", h.shots, a.shots));
    } else if a.shots >= h.shots + 3 {
        say(format!(
            "They shoot more ({} to {}): they are pinning us back.",
            a.shots, h.shots
        ));
        suggest = Some("› Win the ball higher: Instructions, More pressing");
    }
    if h.shots >= 3 && h.on_target * 3 < h.shots {
        say("We shoot badly: few shots on target.".to_string());
    }
    match h.pass_accuracy() {
        Some(v) if v >= 85 => say(format!("Our passing is clean ({v}%).")),
        Some(v) if v < 70 => say(format!("We give the ball away too often ({v}% completed).")),
        _ => {}
    }
    if a.on_target >= h.on_target + 3 {
        say("Their keeper has little to do, ours too much.".to_string());
    }
    if let Some(text) = suggest {
        out.push((text.to_string(), Some(Page::Istruzioni)));
    }
    out
}

/// How tired a man looks on the pitch, in words, with its colour.
const fn tiredness(milli: u16) -> (&'static str, Color32) {
    if milli >= 600 {
        ("tired", Colors::ACCENT)
    } else if milli >= 300 {
        ("weary", Colors::MUTED)
    } else {
        ("fresh", Color32::from_rgb(0x6F, 0xC2, 0x8F))
    }
}

/// How a man is this morning, in words (plane C), with its colour.
fn condition(m: &ds_career::SquadMan) -> (&'static str, Color32) {
    if m.banned {
        ("suspended", Color32::from_rgb(0xE0, 0x6C, 0x6C))
    } else if m.tired >= 0.6 {
        ("tired", Colors::ACCENT)
    } else if m.tired >= 0.3 {
        ("weary", Colors::MUTED)
    } else {
        ("fresh", Color32::from_rgb(0x6F, 0xC2, 0x8F))
    }
}

impl eframe::App for AndroidApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.scenario == Scenario::Partita && self.match_view.is_playing() {
            // The real time since the last frame: with a repaint every
            // 100 ms, `stable_dt` (a smoothed frame time) would slow the
            // match down several times.
            self.match_view
                .advance(ctx.input(|i| i.unstable_dt).min(0.25));
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        // The preset reads the screen as it is (before the zoom); a tablet
        // is the same shell drawn larger, spacing and icons included.
        let size = ctx.screen_rect().size() * ctx.zoom_factor();
        self.m = Metrics::of(Preset::of(size));
        let zoom = if self.m.preset == Preset::Grande {
            1.25
        } else {
            1.0
        };
        if (ctx.zoom_factor() - zoom).abs() > f32::EPSILON {
            ctx.set_zoom_factor(zoom);
        }
        self.view = if size.x > size.y {
            ViewMode::C
        } else {
            ViewMode::A
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Colors::BG))
            .show(ctx, |ui| {
                let full = ui.available_rect_before_wrap();
                match (self.view, self.scenario) {
                    (ViewMode::A, Scenario::Partita) => self.paint_a_partita(ui, full),
                    (ViewMode::A, Scenario::Settimana) => self.paint_a_settimana(ui, full),
                    (ViewMode::C, _) => self.paint_shell(ui, full),
                }
            });
    }
}

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Calcio Vero",
        options,
        Box::new(|_cc| Ok(Box::new(AndroidApp::default()))),
    ) {
        eprintln!("ds-gui-android: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The phone's clock follows the record's playhead.
    #[test]
    fn the_clock_comes_from_the_match_view() {
        let mut app = AndroidApp::default();
        let read = |a: &AndroidApp| {
            a.match_view
                .clock()
                .split(':')
                .next()
                .unwrap_or("0")
                .parse::<u32>()
                .unwrap_or(0)
        };
        assert_eq!(app.minute(), read(&app));
        app.match_view.advance(1_000.0);
        assert_eq!(app.minute(), read(&app));
        assert_ne!(app.minute(), 0);
    }

    /// The board shows the vice's eleven, by the shirts of the squad, not
    /// letters: eleven men, eleven different numbers.
    #[test]
    fn the_board_is_the_vices_eleven_by_shirt() {
        let app = AndroidApp::default();
        let xi = app.proposal_shirts();
        assert_eq!(xi.len(), 11);
        let mut shirts: Vec<u32> = xi.iter().map(|(_, s)| *s).collect();
        shirts.sort_unstable();
        shirts.dedup();
        assert_eq!(shirts.len(), 11);
    }

    /// The preset follows the short side: an older phone, most phones, a
    /// tablet; turning the screen does not change it.
    #[test]
    fn the_preset_follows_the_short_side() {
        assert_eq!(Preset::of(Vec2::new(640.0, 360.0)), Preset::Piccolo);
        assert_eq!(Preset::of(Vec2::new(844.0, 390.0)), Preset::Medio);
        assert_eq!(Preset::of(Vec2::new(390.0, 844.0)), Preset::Medio);
        assert_eq!(Preset::of(Vec2::new(1280.0, 800.0)), Preset::Grande);
        for p in [Preset::Piccolo, Preset::Medio, Preset::Grande] {
            assert!(Metrics::of(p).item_max >= 48.0, "{p:?}");
        }
    }

    /// The post tells the career's agenda (ADR-129, ADR-061): the open
    /// line-up is in it, leading to the board.
    #[test]
    fn the_post_tells_the_open_line_up() {
        let app = AndroidApp::default();
        let post = app.post();
        let last = post.last().expect("the line-up is open");
        assert!(last.title.starts_with("Line-up by day "), "{}", last.title);
        assert_eq!(last.to, Page::Lavagna);
    }

    #[test]
    fn a_first_half_stoppage_is_still_the_first_half() {
        let first = half_title(45, false);
        assert!(first.contains("primo tempo"), "{first}");
        assert!(!first.contains("secondo tempo"), "{first}");
        assert!(half_title(45, true).contains("secondo tempo"));
    }
}
