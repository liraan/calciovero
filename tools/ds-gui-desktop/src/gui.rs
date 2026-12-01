//! Desktop GUI — riproduzione di `context/previews/gui-live-preview.html` (ADR-055, ADR-061).
#![allow(missing_docs)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::struct_excessive_bools)]
#![allow(clippy::option_if_let_else)]
#![allow(clippy::manual_find)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::needless_pass_by_value)]
#![allow(clippy::many_single_char_names)]
#![allow(clippy::missing_const_for_fn)]
#![allow(clippy::suboptimal_flops)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::unused_self)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_pass_by_ref_mut)]
#![allow(clippy::disallowed_methods)]
#![allow(clippy::match_same_arms)]

use ds_career::{Absence, Career, Decision, News, StopOn};
use ds_gui_view::{MatchView, Palette as ViewPalette};
use ds_world::Pack;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Shape, Vec2,
};

type Appt = (&'static str, &'static str, &'static str);
type Player = (
    u32,
    &'static str,
    &'static str,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    usize,
    u32,
    &'static str,
    &'static str,
);

const DAY_NUM: [u32; 7] = [23, 24, 25, 26, 27, 28, 29];
const DAYS: [(&str, &[Appt]); 7] = [
    (
        "Lun",
        &[
            (
                "10:00",
                "Allenamento · tattica con palla",
                "Uscita a 3 contro la pressione alta, terzini alti.",
            ),
            ("18:30", "Rapporto medico", "Nessun nuovo problema."),
        ],
    ),
    (
        "Mar",
        &[
            (
                "10:00",
                "Allenamento · tattica con palla",
                "Uscita a 3 contro la pressione alta, terzini alti.",
            ),
            (
                "14:30",
                "Video",
                "La struttura ultima partita: i gol subiti da spazzata ripresa.",
            ),
            ("16:00", "Colloquio con Home 6", "Vuole più minuti."),
        ],
    ),
    (
        "Mer",
        &[(
            "11:00",
            "Rapporto osservatori",
            "Fascia ampia sul passaggio: da rivedere.",
        )],
    ),
    (
        "Gio",
        &[("15:00", "Video · analisi", "Tiri da vicino e duelli aerei.")],
    ),
    (
        "Ven",
        &[("10:30", "Rifinitura", "Calci piazzati, seconda palla.")],
    ),
    (
        "Sab",
        &[(
            "15:00",
            "PARTITA · Home — Real Valcastello",
            "Guarda dal tablet: premi qui sotto.",
        )],
    ),
    ("Dom", &[("—", "Riposo", "Nessun impegno.")]),
];
const LABEL: [&str; 4] = ["Scarso", "Nella media", "Buono", "Eccellente"];
const GROUPS: [(&str, &[&str]); 4] = [
    (
        "Cognitivo",
        &["Lettura", "Visione", "Anticipo", "Decisione"],
    ),
    (
        "Possesso",
        &[
            "Passaggio",
            "Primo controllo",
            "Dribbling",
            "Cross",
            "Colpo di testa",
        ],
    ),
    (
        "Non possesso",
        &["Marcatura", "Intercetto", "Contrasto", "Copertura"],
    ),
    (
        "Fisico",
        &[
            "Velocità",
            "Accelerazione",
            "Resistenza",
            "Forza",
            "Gioco aereo",
        ],
    ),
];
const HOME_POS: [(f32, f32); 11] = [
    (12., 26.),
    (22., 45.),
    (30., 70.),
    (44., 38.),
    (39., 57.),
    (58., 20.),
    (64., 44.),
    (68., 63.),
    (56., 83.),
    (20., 83.),
    (50., 50.),
];
const HOME_NUM: [u32; 11] = [1, 4, 5, 7, 9, 10, 12, 13, 14, 15, 20];
const AWAY_POS: [(f32, f32); 11] = [
    (88., 50.),
    (74., 22.),
    (70., 40.),
    (70., 60.),
    (78., 78.),
    (62., 34.),
    (62., 50.),
    (62., 66.),
    (52., 28.),
    (50., 72.),
    (44., 50.),
];
const PLAYERS: [Player; 16] = [
    (
        1,
        "Davide Sereni",
        "Portiere",
        24,
        12,
        1080,
        0,
        0,
        71,
        2,
        0,
        "Preparatore M. Riva",
        "24 nov",
    ),
    (
        2,
        "Matteo Coliani",
        "Portiere",
        21,
        2,
        180,
        0,
        0,
        68,
        1,
        2,
        "Osservatore L. Bellini",
        "22 nov",
    ),
    (
        4,
        "Luca Lomato",
        "Terzino",
        22,
        11,
        946,
        0,
        2,
        82,
        2,
        1,
        "Preparatore M. Riva",
        "24 nov",
    ),
    (
        5,
        "Alessio Ferrari",
        "Terzino",
        20,
        8,
        650,
        0,
        1,
        76,
        1,
        2,
        "Preparatore M. Riva",
        "20 nov",
    ),
    (
        6,
        "Alessio Gianello",
        "Terzino",
        27,
        12,
        1024,
        1,
        0,
        79,
        2,
        0,
        "Preparatore M. Riva",
        "24 nov",
    ),
    (
        8,
        "Riccardo Ricesi",
        "Terzino",
        31,
        12,
        1080,
        0,
        1,
        84,
        2,
        0,
        "Preparatore M. Riva",
        "24 nov",
    ),
    (
        7,
        "Daniele Pellelo",
        "Centrocampista",
        28,
        12,
        988,
        2,
        1,
        86,
        3,
        0,
        "Analista S. Fonti",
        "24 nov",
    ),
    (
        9,
        "Nicola Valotti",
        "Centrocampista",
        25,
        12,
        1042,
        3,
        4,
        88,
        3,
        0,
        "Analista S. Fonti",
        "24 nov",
    ),
    (
        10,
        "Stefano Toroni",
        "Centrocampista",
        29,
        11,
        901,
        1,
        2,
        81,
        2,
        0,
        "Analista S. Fonti",
        "24 nov",
    ),
    (
        11,
        "Alessio Vitetti",
        "Centrocampista",
        23,
        9,
        612,
        1,
        0,
        77,
        2,
        1,
        "Osservatore L. Bellini",
        "21 nov",
    ),
    (
        12,
        "Fabio Ricuci",
        "Esterno",
        26,
        12,
        967,
        2,
        3,
        80,
        2,
        0,
        "Analista S. Fonti",
        "24 nov",
    ),
    (
        13,
        "Paolo Vitari",
        "Esterno",
        22,
        7,
        438,
        0,
        1,
        74,
        1,
        2,
        "Osservatore L. Bellini",
        "22 nov",
    ),
    (
        14,
        "Tommaso Carucci",
        "Esterno",
        24,
        10,
        755,
        1,
        2,
        79,
        2,
        1,
        "Preparatore M. Riva",
        "24 nov",
    ),
    (
        15,
        "Andrea Torardi",
        "Attaccante",
        30,
        12,
        1018,
        6,
        2,
        72,
        3,
        0,
        "Analista S. Fonti",
        "24 nov",
    ),
    (
        18,
        "Marco Fenzi",
        "Attaccante",
        19,
        5,
        274,
        1,
        0,
        69,
        1,
        2,
        "Osservatore L. Bellini",
        "23 nov",
    ),
    (
        20,
        "Giulio Roversi",
        "Attaccante",
        27,
        12,
        883,
        4,
        3,
        75,
        2,
        1,
        "Analista S. Fonti",
        "24 nov",
    ),
];
const OPPONENTS: [(u32, &str, &str, usize); 11] = [
    (1, "Andrea Valli", "Portiere", 2),
    (2, "Simone Brevi", "Terzino", 1),
    (3, "Marco Zanetti", "Terzino", 2),
    (4, "Luca Ferroni", "Difensore", 2),
    (5, "Pietro Sala", "Difensore", 1),
    (6, "Davide Moretti", "Centrocampista", 2),
    (7, "Emanuele Rossi", "Centrocampista", 3),
    (8, "Federico Conti", "Centrocampista", 2),
    (9, "Gabriele Serra", "Attaccante", 3),
    (10, "Nicola Fabbri", "Attaccante", 2),
    (11, "Roberto Viti", "Esterno", 1),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeId {
    Lavagna,
    Notte,
    Carta,
    Contrasto,
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    rail: Color32,
    solid: Color32,
    line: Color32,
    chalk: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    accent_ink: Color32,
    club: Color32,
    club2: Color32,
    club_ink: Color32,
    pitch: Color32,
    pitch2: Color32,
}

impl Palette {
    fn get(id: ThemeId) -> Self {
        match id {
            ThemeId::Lavagna => Self {
                bg: rgb(0x0D, 0x17, 0x13),
                rail: rgb(0x0A, 0x12, 0x0F),
                solid: rgb(0x18, 0x25, 0x1F),
                line: rgba(235, 255, 240, 40),
                chalk: rgba(235, 255, 240, 163),
                text: rgb(0xEE, 0xF5, 0xF0),
                muted: rgb(0x9C, 0xB2, 0xA5),
                accent: rgb(0xF0, 0xB2, 0x4A),
                accent_ink: rgb(0x24, 0x18, 0x03),
                club: rgb(0xC8, 0x41, 0x3A),
                club2: rgb(0x8E, 0x2B, 0x27),
                club_ink: Color32::WHITE,
                pitch: rgb(0x12, 0x3A, 0x2B),
                pitch2: rgb(0x16, 0x43, 0x32),
            },
            ThemeId::Notte => Self {
                bg: rgb(0x09, 0x0D, 0x12),
                rail: rgb(0x06, 0x09, 0x0D),
                solid: rgb(0x13, 0x1A, 0x23),
                line: rgba(205, 222, 240, 36),
                chalk: rgba(210, 228, 245, 153),
                text: rgb(0xE8, 0xEE, 0xF6),
                muted: rgb(0x91, 0xA3, 0xB6),
                accent: rgb(0xF3, 0xBD, 0x55),
                accent_ink: rgb(0x24, 0x18, 0x03),
                club: rgb(0xC8, 0x41, 0x3A),
                club2: rgb(0x8E, 0x2B, 0x27),
                club_ink: Color32::WHITE,
                pitch: rgb(0x11, 0x1C, 0x28),
                pitch2: rgb(0x16, 0x25, 0x34),
            },
            ThemeId::Carta => Self {
                bg: rgb(0xE9, 0xE3, 0xD5),
                rail: rgb(0xDE, 0xD6, 0xC4),
                solid: rgb(0xFF, 0xFD, 0xF6),
                line: rgba(40, 55, 35, 36),
                chalk: rgba(35, 50, 32, 143),
                text: rgb(0x20, 0x26, 0x1D),
                muted: rgb(0x62, 0x70, 0x5A),
                accent: rgb(0xB9, 0x76, 0x1F),
                accent_ink: rgb(0xFF, 0xF9, 0xEA),
                club: rgb(0xC8, 0x41, 0x3A),
                club2: rgb(0x8E, 0x2B, 0x27),
                club_ink: Color32::WHITE,
                pitch: rgb(0xCD, 0xD6, 0xBD),
                pitch2: rgb(0xD7, 0xDE, 0xC8),
            },
            ThemeId::Contrasto => Self {
                bg: Color32::BLACK,
                rail: Color32::BLACK,
                solid: Color32::BLACK,
                line: Color32::WHITE,
                chalk: Color32::WHITE,
                text: Color32::WHITE,
                muted: Color32::WHITE,
                accent: Color32::WHITE,
                accent_ink: Color32::BLACK,
                club: Color32::BLACK,
                club2: Color32::BLACK,
                club_ink: Color32::WHITE,
                pitch: Color32::BLACK,
                pitch2: Color32::BLACK,
            },
        }
    }
    fn view(self) -> ViewPalette {
        ViewPalette {
            grass: self.pitch,
            stripe: self.pitch2,
            chalk: self.chalk,
            home: self.club,
            home_ink: self.club_ink,
            away: rgb(0x6A, 0xA0, 0xE6),
            away_ink: rgb(0x08, 0x12, 0x1E),
            referee: self.text,
            ball: Color32::WHITE,
            time: self.text,
        }
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sheet {
    Giornata,
    Appuntamenti,
    Posta,
    Allenamento,
    Rosa,
    Energia,
    Statistiche,
    Cronaca,
}
impl Sheet {
    const ALL: [Self; 8] = [
        Self::Giornata,
        Self::Appuntamenti,
        Self::Posta,
        Self::Allenamento,
        Self::Rosa,
        Self::Energia,
        Self::Statistiche,
        Self::Cronaca,
    ];
    const RAIL: [Self; 7] = [
        Self::Giornata,
        Self::Posta,
        Self::Allenamento,
        Self::Rosa,
        Self::Energia,
        Self::Statistiche,
        Self::Cronaca,
    ];
    fn idx(self) -> usize {
        match self {
            Self::Giornata => 0,
            Self::Appuntamenti => 1,
            Self::Posta => 2,
            Self::Allenamento => 3,
            Self::Rosa => 4,
            Self::Energia => 5,
            Self::Statistiche => 6,
            Self::Cronaca => 7,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Giornata => "Calendario",
            Self::Appuntamenti => "Appuntamenti",
            Self::Posta => "Posta",
            Self::Allenamento => "Allenamento",
            Self::Rosa => "Rosa",
            Self::Energia => "Energia",
            Self::Statistiche => "Statistiche",
            Self::Cronaca => "Cronaca",
        }
    }
    fn size(self) -> Vec2 {
        match self {
            Self::Rosa => Vec2::new(540., 480.),
            Self::Appuntamenti => Vec2::new(400., 300.),
            Self::Giornata => Vec2::new(332., 380.),
            Self::Posta => Vec2::new(332., 340.),
            Self::Allenamento => Vec2::new(332., 360.),
            Self::Energia => Vec2::new(332., 260.),
            Self::Statistiche | Self::Cronaca => Vec2::new(332., 300.),
        }
    }
    fn pos(self) -> Pos2 {
        match self {
            Self::Giornata => p2(120., 24.),
            Self::Appuntamenti => p2(320., 96.),
            Self::Posta => p2(120., 370.),
            Self::Allenamento => p2(120., 360.),
            Self::Rosa => p2(450., 50.),
            Self::Energia => p2(486., 350.),
            Self::Statistiche => p2(706., 40.),
            Self::Cronaca => p2(706., 520.),
        }
    }
}
fn p2(x: f32, y: f32) -> Pos2 {
    Pos2::new(x, y)
}
fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum PlayerTab {
    #[default]
    Profilo,
    Statistiche,
    Allenamento,
    Trasferimenti,
    Contratto,
    Infortuni,
}

pub struct GuiApp {
    /// The career the agenda reads (ADR-129): club 0 of the shipped world.
    career: Option<Career>,
    view: MatchView,
    theme: ThemeId,
    day: usize,
    view_day: usize,
    phase: usize,
    open: [bool; 8],
    win_pos: [Option<Pos2>; 8],
    drag: Option<(usize, Vec2)>,
    resize_drag: Option<(usize, Pos2, Vec2)>,
    win_size: [Vec2; 8],
    win_rect: [Option<Rect>; 8],
    dot_pressed: Option<(usize, Pos2)>,
    card_player: Option<usize>,
    card_tab: PlayerTab,
    card_history: usize,
    card_edit: [[usize; 8]; 4],
    card_pos: Option<Pos2>,
    card_size: Vec2,
    card_rect: Option<Rect>,
    home_pos: [(f32, f32); 11],
    hover_dot: Option<(bool, usize)>,
    open_row: Option<usize>,
    open_event: Option<usize>,
    detail: Option<(String, String)>,
    istr_open: bool,
    istr_chips: [[bool; 8]; 3],
    calendar_open: bool,
    continue_open: bool,
    menu_open: bool,
    tablet_open: bool,
    tablet_pos: Option<Pos2>,
    tablet_size: Vec2,
    tablet_rect: Option<Rect>,
    tablet_speed: usize,
    first_frame: bool,
}

impl Default for GuiApp {
    fn default() -> Self {
        let day = Career::new(Pack::v1(), 42, 0)
            .ok()
            .map_or(0, |c| usize::try_from(c.day()).unwrap_or(0).min(6));
        let mut open = [false; 8];
        open[Sheet::Rosa.idx()] = true;
        let mut win_pos = [None; 8];
        let mut win_size = [Vec2::new(332.0, 300.0); 8];
        for s in Sheet::ALL {
            win_pos[s.idx()] = Some(s.pos());
            win_size[s.idx()] = s.size();
        }
        Self {
            career: Career::new(Pack::v1(), 42, 0).ok(),
            view: MatchView::new(42).expect("the seed's fixture"),
            theme: ThemeId::Lavagna,
            day,
            view_day: day,
            phase: 0,
            open,
            win_pos,
            drag: None,
            resize_drag: None,
            win_size,
            win_rect: [None; 8],
            dot_pressed: None,
            card_player: None,
            card_tab: PlayerTab::Profilo,
            card_history: 0,
            card_edit: [[0; 8]; 4],
            card_pos: None,
            card_size: Vec2::new(900.0, 640.0),
            card_rect: None,
            home_pos: HOME_POS,
            hover_dot: None,
            open_row: None,
            open_event: None,
            detail: None,
            istr_open: false,
            istr_chips: [[true, false, false, false, false, false, false, false]; 3],
            calendar_open: false,
            continue_open: false,
            menu_open: false,
            tablet_open: false,
            tablet_pos: None,
            tablet_size: Vec2::new(1240.0, 680.0),
            tablet_rect: None,
            tablet_speed: 1,
            first_frame: true,
        }
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.style_mut(|s| {
            s.visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
            s.visuals.widgets.active.bg_stroke = egui::Stroke::NONE;
            s.visuals.widgets.hovered.fg_stroke = egui::Stroke::NONE;
            s.visuals.widgets.active.fg_stroke = egui::Stroke::NONE;
            s.interaction.resize_grab_radius_side = 0.0;
        });
        if self.first_frame {
            ctx.memory_mut(|m| {
                m.reset_areas();
                m.data.clear();
            });
            self.first_frame = false;
        }
        if self.scenario() == 1 {
            let dt = ctx.input(|i| i.stable_dt);
            self.view.advance(dt);
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let pal = Palette::get(self.theme);
        egui::SidePanel::left("rail")
            .resizable(false)
            .exact_width(60.0)
            .frame(egui::Frame::new().fill(pal.rail))
            .show(ctx, |ui| self.rail(ui, pal));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(pal.bg))
            .show(ctx, |ui| self.board(ui, pal));
        self.top_overlays(ctx, pal);
        self.menus(ctx, pal);
        self.istr_menu(ctx, pal);
        self.windows(ctx, pal);
        self.player_card(ctx, pal);
        self.tablet(ctx, pal);
        self.detail_overlay(ctx, pal);
    }
}

impl GuiApp {
    fn scenario(&self) -> usize {
        usize::from(self.day == 5)
    }

    fn drag_window(
        &mut self,
        ui: &egui::Ui,
        key: usize,
        area: Rect,
        current: Option<Pos2>,
        size: &mut Vec2,
        outer_hint: Option<Rect>,
    ) -> Option<Pos2> {
        let secondary = ui.input(|i| i.pointer.button_down(egui::PointerButton::Secondary));
        let primary = ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
        let hover = ui.input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()));
        let outer =
            outer_hint.unwrap_or_else(|| Rect::from_min_size(current.unwrap_or(area.min), *size));
        if secondary || primary {
            if let Some(p) = hover {
                if self.drag.is_none() && self.resize_drag.is_none() {
                    let corner = p2(outer.max.x - 18.0, outer.max.y - 18.0);
                    if p.x > corner.x && p.y > corner.y {
                        self.resize_drag = Some((key, p, *size));
                    } else if secondary && outer.contains(p) {
                        let anchor = outer.min;
                        self.drag = Some((key, anchor - p));
                    }
                }
            }
            if let Some((k, start, initial)) = self.resize_drag {
                if k == key {
                    if let Some(p) = hover {
                        *size = Vec2::new(
                            (initial.x + p.x - start.x).max(240.0),
                            (initial.y + p.y - start.y).max(90.0),
                        );
                        return current;
                    }
                }
            }
            if let Some((k, off)) = self.drag {
                if k == key {
                    if let Some(p) = hover {
                        return Some(p + off);
                    }
                }
            }
        } else {
            self.drag = None;
            self.resize_drag = None;
        }
        current
    }

    fn resize_handle(ui: &mut egui::Ui, rect: Rect, pal: Palette) {
        let max = rect.max;
        let p = ui.painter();
        let s = egui::Stroke::new(1.5_f32, pal.muted);
        for i in 0..3 {
            let o = i as f32 * 5.0;
            p.line_segment(
                [
                    p2(max.x - 16.0 + o, max.y - 4.0),
                    p2(max.x - 4.0, max.y - 16.0 + o),
                ],
                s,
            );
        }
    }

    fn window_frame(pal: Palette) -> egui::Frame {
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

    fn draw_icon(ui: &mut egui::Ui, r: Rect, sheet: Sheet, color: Color32) {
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

    fn rail(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let (crest, resp) = ui.allocate_exact_size(Vec2::new(50., 50.), Sense::click());
            let c = crest.center();
            let shield = vec![
                p2(c.x, c.y - 20.),
                p2(c.x + 15., c.y - 15.),
                p2(c.x + 15., c.y + 3.),
                p2(c.x + 10., c.y + 12.),
                p2(c.x, c.y + 19.),
                p2(c.x - 10., c.y + 12.),
                p2(c.x - 15., c.y + 3.),
                p2(c.x - 15., c.y - 15.),
            ];
            ui.painter().add(Shape::convex_polygon(
                shield,
                pal.club,
                egui::Stroke::new(1.5_f32, pal.club_ink),
            ));
            ui.painter().text(
                p2(c.x, c.y - 3.),
                Align2::CENTER_CENTER,
                "AM",
                FontId::proportional(14.),
                pal.club_ink,
            );
            if resp.on_hover_text("Alessio Marini").clicked() {
                self.card_player = None;
            }
            ui.add_space(8.0);
            for (n, sheet) in Sheet::RAIL.iter().enumerate() {
                if n == 3 || n == 5 {
                    ui.add_space(4.0);
                }
                let (ir, iresp) = ui.allocate_exact_size(Vec2::new(50., 50.), Sense::click());
                Self::draw_icon(
                    ui,
                    ir,
                    *sheet,
                    if self.open[sheet.idx()] {
                        pal.club
                    } else {
                        pal.muted
                    },
                );
                if iresp.on_hover_text(sheet.title()).clicked() {
                    let i = sheet.idx();
                    self.open[i] = !self.open[i];
                }
            }
        });
    }

    fn board(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let rect = ui.available_rect_before_wrap();
        let p = ui.painter_at(rect);
        p.rect_filled(rect, CornerRadius::ZERO, pal.pitch);
        for i in (1..12).step_by(2) {
            let x0 = rect.min.x + rect.width() * i as f32 / 12.;
            p.rect_filled(
                Rect::from_min_max(p2(x0, rect.min.y), p2(x0 + rect.width() / 12., rect.max.y)),
                CornerRadius::ZERO,
                pal.pitch2,
            );
        }
        let chalk =
            Color32::from_rgba_unmultiplied(pal.chalk.r(), pal.chalk.g(), pal.chalk.b(), 163);
        p.line_segment(
            [
                p2(rect.center().x, rect.min.y),
                p2(rect.center().x, rect.max.y),
            ],
            egui::Stroke::new(1.0_f32, chalk),
        );
        let circle_r = rect.width() * 0.095;
        p.circle_stroke(rect.center(), circle_r, egui::Stroke::new(1.0_f32, chalk));
        for side in [0., 1.] {
            let x = if side == 0. { rect.min.x } else { rect.max.x };
            let w = if side == 0. {
                rect.width() * 0.15
            } else {
                -rect.width() * 0.15
            };
            let box_ = Rect::from_min_max(
                p2(x, rect.min.y + rect.height() * 0.21),
                p2(x + w, rect.min.y + rect.height() * 0.79),
            );
            let six = Rect::from_min_max(
                p2(x, rect.min.y + rect.height() * 0.37),
                p2(x + w * 0.33, rect.min.y + rect.height() * 0.63),
            );
            for r in [box_, six] {
                let s = egui::Stroke::new(1.0_f32, chalk);
                let a = p2(r.min.x, r.min.y);
                let b = p2(r.max.x, r.min.y);
                let cc = p2(r.min.x, r.max.y);
                let d = p2(r.max.x, r.max.y);
                p.line_segment([a, b], s);
                p.line_segment([a, cc], s);
                p.line_segment([b, d], s);
                p.line_segment([cc, d], s);
            }
        }
        let hover = ui.input(|i| i.pointer.hover_pos());
        let primary = ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
        if !primary {
            if let Some((i, start)) = self.dot_pressed {
                if let Some(h) = hover {
                    if (h - start).length() < 3.0 {
                        self.card_player = Some(i);
                        self.card_tab = PlayerTab::Profilo;
                    }
                }
                self.dot_pressed = None;
            }
        }
        self.hover_dot = None;
        for i in 0..11 {
            let (x, y) = self.home_pos[i];
            let center = p2(
                rect.min.x + rect.width() * x / 100.,
                rect.min.y + rect.height() * y / 100.,
            );
            if let Some(h) = hover {
                if (h - center).length() < 14. {
                    self.hover_dot = Some((true, i));
                }
            }
            if primary && self.hover_dot == Some((true, i)) {
                if self.dot_pressed.is_none() {
                    if let Some(h) = hover {
                        self.dot_pressed = Some((i, h));
                    }
                }
                self.home_pos[i] = (
                    ((hover.unwrap().x - rect.min.x) / rect.width() * 100.).clamp(2., 98.),
                    ((hover.unwrap().y - rect.min.y) / rect.height() * 100.).clamp(3., 97.),
                );
            }
            p.circle_filled(center, 12.0, pal.club);
            p.text(
                center,
                Align2::CENTER_CENTER,
                HOME_NUM[i].to_string(),
                FontId::proportional(11.0),
                pal.club_ink,
            );
        }
        for i in 0..11 {
            let (x, y) = AWAY_POS[i];
            let center = p2(
                rect.min.x + rect.width() * x / 100.,
                rect.min.y + rect.height() * y / 100.,
            );
            if let Some(h) = hover {
                if (h - center).length() < 14. {
                    self.hover_dot = Some((false, i));
                }
            }
            p.circle_filled(center, 12.0, rgb(0x6A, 0xA0, 0xE6));
            p.text(
                center,
                Align2::CENTER_CENTER,
                OPPONENTS[i].0.to_string(),
                FontId::proportional(11.0),
                rgb(0x08, 0x12, 0x1E),
            );
            let clicked = ui.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary));
            if clicked && self.hover_dot == Some((false, i)) {
                let o = OPPONENTS[i];
                let report = match self.phase {
                    0 => "il report dell’analista li vede larghi e alti, pronti a ripiegare",
                    1 => "il report li vede compatti sul pallone, con le linee vicine",
                    _ => "il report li vede in blocco basso, con le distanze corte",
                };
                self.detail = Some((
                    format!("Ospite · {} {}", o.0, o.1),
                    format!(
                        "Ruolo: {} · stima {}. Disposizione dal report dell’analista: {}. La sceglie l’allenatore avversario: qui non si sposta.",
                        o.2, LABEL[o.3], report
                    ),
                ));
            }
        }
        if let Some((own, i)) = self.hover_dot {
            let (name, role, q) = if own {
                let p = PLAYERS[i];
                (p.1, p.2, p.9)
            } else {
                let o = OPPONENTS[i];
                (o.1, o.2, o.3)
            };
            let label = format!(
                "{} · {}\n{}{} · stima {}",
                if own { "Casa" } else { "Ospite" },
                name,
                if own { "Casa · " } else { "Ospite · " },
                role,
                LABEL[q]
            );
            egui::Area::new("token-tip".into())
                .order(egui::Order::Foreground)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(pal.solid)
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(8)
                        .inner_margin(6.)
                        .show(ui, |ui| {
                            ui.label(label);
                        });
                });
        }
        egui::Area::new("phase".into())
            .anchor(Align2::CENTER_BOTTOM, v2(0., -18.))
            .show(ui.ctx(), |ui| {
                egui::Frame::new().corner_radius(8).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, label) in ["Possesso", "Non possesso", "Transizione"]
                            .iter()
                            .enumerate()
                        {
                            let b = egui::Button::new(RichText::new(*label).size(11.))
                                .corner_radius(8)
                                .fill(if self.phase == i {
                                    pal.club
                                } else {
                                    rgba(255, 255, 255, 18)
                                });
                            if ui.add(b).clicked() {
                                self.phase = i;
                            }
                        }
                        if ui.button("Istruzioni").clicked() {
                            self.istr_open = !self.istr_open;
                        }
                    });
                });
            });
    }

    fn top_overlays(&mut self, ctx: &egui::Context, pal: Palette) {
        let clock = format!("{} {}", DAYS[self.day].0.to_uppercase(), DAY_NUM[self.day]);
        egui::Area::new("clock".into())
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_TOP, v2(0., 14.))
            .show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(v2(140.0, 34.0), Sense::click());
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(8),
                    rgb(0, 0, 0).gamma_multiply(0.28),
                );
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(8),
                    egui::Stroke::new(1.0_f32, pal.line),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    p2(r.min.x + 10.0, r.center().y),
                    Align2::LEFT_CENTER,
                    clock,
                    FontId::monospace(10.0),
                    pal.muted,
                );
                ui.painter().text(
                    p2(r.max.x - 10.0, r.center().y),
                    Align2::RIGHT_CENTER,
                    "10:00",
                    FontId::monospace(17.0),
                    pal.club_ink,
                );
                if resp.clicked() {
                    self.calendar_open = !self.calendar_open;
                }
            });
        egui::Area::new("top-right".into())
            .order(egui::Order::Foreground)
            .anchor(Align2::RIGHT_TOP, v2(-16., 12.))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (sys, resp) = ui.allocate_exact_size(Vec2::new(40., 40.), Sense::click());
                    let p = ui.painter();
                    let s = egui::Stroke::new(3.0_f32, pal.accent);
                    let c = sys.center();
                    p.rect_stroke(
                        Rect::from_center_size(c, Vec2::new(32., 32.)),
                        CornerRadius::same(9),
                        s,
                        egui::StrokeKind::Outside,
                    );
                    p.line_segment([p2(c.x, c.y - 16.), p2(c.x, c.y + 16.)], s);
                    p.circle_stroke(c, 12.5, s);
                    p.circle_filled(c, 3.8, pal.accent);
                    if resp.clicked() {
                        self.menu_open = !self.menu_open;
                    }
                    ui.add_space(8.);
                    let b = egui::Button::new(
                        RichText::new("Continua ›").strong().color(pal.accent_ink),
                    )
                    .fill(pal.accent)
                    .corner_radius(10);
                    if ui.add(b).clicked() {
                        self.continue_open = !self.continue_open;
                    }
                });
            });
    }

    fn menus(&mut self, ctx: &egui::Context, pal: Palette) {
        if self.calendar_open {
            egui::Area::new("calendar".into())
                .order(egui::Order::Foreground)
                .anchor(Align2::CENTER_TOP, v2(0., 46.))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(pal.solid)
                        .corner_radius(10)
                        .inner_margin(5)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (i, (name, _)) in DAYS.iter().enumerate() {
                                    let fill = if i == 5 {
                                        pal.club2
                                    } else if i == self.view_day {
                                        pal.club
                                    } else {
                                        rgba(255, 255, 255, 13)
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(format!(
                                                    "{} {}",
                                                    name.to_uppercase(),
                                                    DAY_NUM[i]
                                                ))
                                                .size(10.5)
                                                .strong(),
                                            )
                                            .fill(fill)
                                            .corner_radius(7),
                                        )
                                        .clicked()
                                    {
                                        self.view_day = i;
                                        self.open[Sheet::Appuntamenti.idx()] = true;
                                        self.calendar_open = false;
                                    }
                                }
                            });
                        });
                });
        }
        if self.continue_open {
            egui::Area::new("continue".into())
                .order(egui::Order::Foreground)
                .anchor(Align2::RIGHT_TOP, v2(-16., 58.))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(pal.solid)
                        .corner_radius(10)
                        .inner_margin(6)
                        .show(ui, |ui| {
                            if ui.button("Un giorno").clicked() {
                                self.day = (self.day + 1).min(6);
                                self.continue_open = false;
                            }
                            if ui.button("Fino alla partita").clicked() {
                                self.day = 5;
                                self.view_day = 5;
                                self.open[Sheet::Appuntamenti.idx()] = true;
                                self.continue_open = false;
                            }
                        });
                });
        }
        if self.menu_open {
            egui::Area::new("system".into())
                .order(egui::Order::Foreground)
                .anchor(Align2::RIGHT_TOP, v2(-16., 58.))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(pal.solid)
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            for (id, name) in [
                                (ThemeId::Lavagna, "Lavagna"),
                                (ThemeId::Notte, "Notte"),
                                (ThemeId::Carta, "Carta"),
                                (ThemeId::Contrasto, "Alto contrasto bianco/nero"),
                            ] {
                                if ui.button(name).clicked() {
                                    self.theme = id;
                                    self.menu_open = false;
                                }
                            }
                            ui.separator();
                            if ui.button("Salva").clicked() {
                                self.menu_open = false;
                            }
                            if ui.button("Carica").clicked() {
                                self.menu_open = false;
                            }
                            if ui.button("Nuova carriera").clicked() {
                                self.menu_open = false;
                            }
                        });
                });
        }
    }

    fn windows(&mut self, ctx: &egui::Context, pal: Palette) {
        for sheet in Sheet::ALL {
            let i = sheet.idx();
            if !self.open[i] {
                continue;
            }
            let mut open = true;
            let mut close_now = false;
            let title = sheet.title().to_owned();
            let current = self.win_pos[i];
            let mut new_pos = current;
            let mut window = egui::Window::new(title)
                .open(&mut open)
                .title_bar(false)
                .movable(false)
                .resizable(false)
                .frame(Self::window_frame(pal))
                .fixed_size(self.win_size[i]);
            if let Some(p) = current {
                window = window.current_pos(p);
            }
            let shown = window.show(ctx, |ui| {
                let area = ui.available_rect_before_wrap();
                let mut size = self.win_size[i];
                new_pos = self.drag_window(ui, i, area, current, &mut size, self.win_rect[i]);
                self.win_size[i] = size;
                let (_, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::click());
                if resp.double_clicked() {
                    close_now = true;
                }
                let outer = self.win_rect[i].unwrap_or_else(|| Rect::from_min_size(area.min, size));
                Self::resize_handle(ui, outer, pal);
                ui.separator();
                self.window_body(ui, sheet, pal);
            });
            self.win_rect[i] = shown.map(|r| r.response.rect);
            if close_now {
                open = false;
            }
            self.win_pos[i] = new_pos;
            self.open[i] = open;
        }
    }

    fn window_body(&mut self, ui: &mut egui::Ui, sheet: Sheet, pal: Palette) {
        match sheet {
            Sheet::Giornata => {
                ui.horizontal_wrapped(|ui| {
                    for (i, (name, _)) in DAYS.iter().enumerate() {
                        if ui.selectable_label(i == self.view_day, *name).clicked() {
                            self.view_day = i;
                        }
                    }
                });
                ui.separator();
                self.appointments(ui, pal, self.view_day);
            }
            Sheet::Appuntamenti => self.appointments(ui, pal, self.view_day),
            Sheet::Posta => self.agenda(ui, pal),
            Sheet::Allenamento => {
                for (when, what, detail) in [
                    (
                        "10:00",
                        "Tattica con palla",
                        "Uscita a 3 contro la pressione alta, terzini alti. Carico: medio.",
                    ),
                    (
                        "14:30",
                        "Video · analisi",
                        "La struttura ultima partita: i gol subiti da spazzata ripresa.",
                    ),
                    (
                        "16:00",
                        "Recupero individuale",
                        "Home 6: carico ridotto dopo l'ultima partita.",
                    ),
                ] {
                    ui.label(RichText::new(format!("{when}  {what}")).strong());
                    if ui
                        .label(RichText::new(detail).color(pal.muted).size(10.5))
                        .clicked()
                    {}
                }
            }
            Sheet::Rosa => self.roster(ui, pal),
            Sheet::Energia => {
                ui.label("Fatica e freschezza lette dal corpo della stagione, con la data dell'ultima partita.");
            }
            Sheet::Statistiche => {
                ui.label("Possesso, tiri, passaggi e falli letti dalla partita registrata — non numeri di prova.");
            }
            Sheet::Cronaca => {
                ui.label(
                    "Ogni riga corrisponde a un evento del record; i tocchi minori restano fuori.",
                );
            }
        }
    }

    /// The agenda (ADR-129): what to decide by when, with the assistant's
    /// proposal, and the club's news; the days run until something is due.
    fn agenda(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let Some(career) = self.career.as_mut() else {
            ui.label(RichText::new("Nessuna carriera.").color(pal.muted));
            return;
        };
        let lines = agenda_lines(career);
        for (when, what, detail) in &lines {
            ui.label(RichText::new(when).monospace().color(pal.muted));
            ui.label(RichText::new(what).strong());
            if !detail.is_empty() {
                ui.label(RichText::new(detail).color(pal.muted).size(10.5));
            }
        }
        ui.separator();
        ui.horizontal(|ui| {
            if let Some(Decision::Lineup { proposal, .. }) = career.agenda().open.first().cloned() {
                if ui.button("Accetta la proposta del vice").clicked() {
                    let _ = career.give_lineup(&proposal.places, proposal.block, proposal.width);
                }
            }
            if !career.is_over() && ui.button("Avanti fino alla prossima decisione ▸").clicked() {
                let _ = career.run_until(StopOn::default());
            }
        });
    }

    fn appointments(&mut self, ui: &mut egui::Ui, pal: Palette, day: usize) {
        let events = DAYS[day].1;
        if events.is_empty() {
            return;
        }
        ui.label(RichText::new(format!("{} · oggi", DAYS[day].0)).strong());
        for (n, (time, what, detail)) in events.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(*time).monospace().color(pal.muted));
                ui.vertical(|ui| {
                    let title =
                        egui::Label::new(RichText::new(*what).strong()).sense(Sense::click());
                    if ui.add(title).clicked() {
                        self.open_event = if self.open_event == Some(n) {
                            None
                        } else {
                            Some(n)
                        };
                    }
                    if self.open_event == Some(n) {
                        ui.label(RichText::new(*detail).color(pal.muted).size(10.5));
                    }
                });
            });
        }
        if day == 5 && ui.button("Apri la partita nel tablet ▸").clicked() {
            self.tablet_open = true;
        }
    }

    fn roster(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.spacing_mut().item_spacing.x = 0.0;
        let headers = [
            "#",
            "GIOCATORE",
            "RUOLO",
            "ETÀ",
            "STIMA",
            "PRES",
            "MIN",
            "GOL",
            "ASS",
            "PASS%",
        ];
        let w = ui.available_width();
        let mut weight = vec![0.05, 0.24, 0.18, 0.06, 0.13];
        if w > 300. {
            weight.push(0.07);
        }
        if w > 340. {
            weight.push(0.08);
        }
        if w > 380. {
            weight.push(0.06);
        }
        if w > 420. {
            weight.push(0.06);
        }
        if w > 460. {
            weight.push(0.07);
        }
        let total: f32 = weight.iter().sum();
        let widths: Vec<f32> = weight.into_iter().map(|x| x * w / total).collect();
        let (hr, _) = ui.allocate_exact_size(v2(w, 20.0), Sense::hover());
        let mut x = hr.min.x;
        for (h, ww) in headers.iter().zip(widths.iter()) {
            ui.painter().text(
                p2(x, hr.center().y),
                Align2::LEFT_CENTER,
                *h,
                FontId::proportional(9.5),
                pal.muted,
            );
            x += ww;
        }
        ui.separator();
        for (n, p) in PLAYERS.iter().enumerate() {
            ui.horizontal(|ui| {
                let number = egui::Label::new(p.0.to_string()).sense(Sense::click());
                if ui.add_sized([widths[0], 20.], number).clicked() {
                    self.open_row = if self.open_row == Some(n) {
                        None
                    } else {
                        Some(n)
                    };
                }
                if ui
                    .add_sized([widths[1], 20.], egui::Button::new(p.1).frame(false))
                    .clicked()
                {
                    self.card_player = Some(n);
                    self.card_tab = PlayerTab::Profilo;
                }
                ui.add_sized([widths[2], 20.], egui::Label::new(p.2));
                ui.add_sized([widths[3], 20.], egui::Label::new(p.3.to_string()));
                ui.add_sized([widths[4], 20.], egui::Label::new(LABEL[p.9]));
                if widths.len() > 5 {
                    ui.add_sized([widths[5], 20.], egui::Label::new(p.4.to_string()));
                }
                if widths.len() > 6 {
                    ui.add_sized([widths[6], 20.], egui::Label::new(p.5.to_string()));
                }
                if widths.len() > 7 {
                    ui.add_sized([widths[7], 20.], egui::Label::new(p.6.to_string()));
                }
                if widths.len() > 8 {
                    ui.add_sized([widths[8], 20.], egui::Label::new(p.7.to_string()));
                }
                if widths.len() > 9 {
                    ui.add_sized([widths[9], 20.], egui::Label::new(format!("{}%", p.8)));
                }
            });
            if self.open_row == Some(n) {
                ui.label(
                    RichText::new(format!(
                        "{} minuti · {} gol · {} assist · {}% passaggi · firma {} ({})",
                        p.5, p.6, p.7, p.8, p.11, p.12
                    ))
                    .color(pal.muted)
                    .size(10.5),
                );
            }
        }
    }

    fn istr_menu(&mut self, ctx: &egui::Context, pal: Palette) {
        if !self.istr_open {
            return;
        }
        egui::Area::new("istr".into()).anchor(Align2::CENTER_BOTTOM, v2(0.,-70.))
            .show(ctx, |ui| {
                egui::Frame::new().corner_radius(8).inner_margin(6).show(ui, |ui| {
                    let groups=[("Possesso",["Tenere palla","Allargare il gioco","Tutti in attacco","Costruire dal basso","Passaggi corti","Cercare profondità","Cambio modulo","Ritmo posato"]),
                        ("Non possesso",["Più pressione","Linea alta","Aspettare","Pressing alto","Chiudere le linee","Marcatura individuale","Blocco basso","Raddoppio sul portatore"]),
                        ("Transizione",["Palla persa · ripiegare","Contropress","Palla recuperata · contropiede","Palla recuperata · tenere","Azione immediata","Ricomporre il blocco","Attacco rapido","Ripiegamento alto"])];
                    for (gi, (g, chips)) in groups.into_iter().enumerate() {
                        ui.label(RichText::new(g).size(9.).color(pal.muted));
                        ui.horizontal_wrapped(|ui| { for (i,chip) in chips.iter().enumerate() {
                            if ui.selectable_label(self.istr_chips[gi][i],*chip).clicked() {
                                self.istr_chips[gi][i] = !self.istr_chips[gi][i];
                                self.detail=Some(("Istruzione · ".to_owned()+chip,
                                    "Canale dalla panchina scelto dal gioco (voce, gesto, foglietto al riposo). Livello 3: vedi chi l'ha ricevuta sulla lavagna.".to_owned()));
                            }
                        } });
                    }
                });
            });
    }

    fn detail_overlay(&mut self, ctx: &egui::Context, pal: Palette) {
        let Some((title, text)) = self.detail.clone() else {
            return;
        };
        egui::Area::new("detail".into())
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(pal.solid)
                    .corner_radius(14)
                    .inner_margin(18)
                    .stroke(egui::Stroke::new(1.0_f32, pal.line))
                    .show(ui, |ui| {
                        ui.label(RichText::new(&title).size(16.).strong());
                        ui.label(RichText::new(&text).size(11.5).color(pal.muted));
                        if ui.button("Chiudi").clicked() {
                            self.detail = None;
                        }
                    });
            });
    }

    /// Own players are observed at 100%: bands, not exact numbers.
    fn observed_level(p: &Player, attr: &str) -> usize {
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

    fn dots(ui: &mut egui::Ui, level: usize, pal: Palette) {
        ui.horizontal(|ui| {
            for k in 0..4 {
                let color = if k <= level { pal.club } else { pal.line };
                ui.painter()
                    .circle_filled(ui.cursor().min + v2(4., 7.), 3., color);
                ui.add_space(10.);
            }
        });
    }

    fn edit_row(ui: &mut egui::Ui, label: &str, options: &[&str], index: &mut usize, pal: Palette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(10.5).color(pal.muted));
            let value = options[*index % options.len()];
            let b = egui::Button::new(RichText::new(value).size(10.5).strong()).frame(false);
            if ui.add(b).clicked() {
                *index = (*index + 1) % options.len();
            }
        });
    }

    fn panel<S: Into<String> + Clone>(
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

    fn player_card(&mut self, ctx: &egui::Context, pal: Palette) {
        let Some(n) = self.card_player else {
            return;
        };
        let p = PLAYERS[n];
        let size = self.card_size;
        let mut open = true;
        let mut close_now = false;
        let title = format!("{} · {}", p.1, p.0);
        let current = self.card_pos;
        let mut new_pos = current;
        let mut window = egui::Window::new(title)
            .open(&mut open)
            .title_bar(false)
            .movable(false)
            .resizable(false)
            .frame(Self::window_frame(pal))
            .fixed_size(size);
        if let Some(pos) = current {
            window = window.current_pos(pos);
        }
        let shown = window.show(ctx, |ui| {
            let area = ui.available_rect_before_wrap();
            let mut card_size = size;
            new_pos = self.drag_window(ui, 8, area, current, &mut card_size, None);
            self.card_size = card_size;
            let (_, resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::click());
            if resp.double_clicked() {
                close_now = true;
            }
            let card_outer = self
                .card_rect
                .unwrap_or_else(|| Rect::from_min_size(area.min, card_size));
            Self::resize_handle(ui, card_outer, pal);
            ui.separator();
            ui.horizontal(|ui| {
                let (photo, _) = ui.allocate_exact_size(Vec2::new(88., 108.), Sense::hover());
                Self::portrait(ui, photo, p.0, pal);
                ui.vertical(|ui| {
                    ui.label(RichText::new(p.1).size(20.).strong());
                    ui.label(RichText::new(p.2).color(pal.accent).strong());
                    ui.label(
                        RichText::new(format!("Età {} · maglia {}", p.3, p.0)).color(pal.muted),
                    );
                    ui.label(
                        RichText::new(format!("Firma {} · {}", p.11, p.12))
                            .color(pal.muted)
                            .size(10.5),
                    );
                });
            });
            let birth = format!(
                "{:02}/{:02}/{}",
                1 + (n * 3) % 28,
                1 + (n * 5) % 12,
                1995 + n % 9
            );
            let height = 174 + (n * 7) % 19;
            let weight = 67 + (n * 5) % 17;
            let foot = ["Destro", "Sinistro", "Entrambi"][if n % 3 == 0 { 2 } else { n % 2 }];
            let positions: &[&str] = match p.2 {
                "Portiere" => &["Portiere"],
                "Terzino" => &["Terzino", "Esterno"],
                "Centrocampista" => &["Centrocampista", "Trequarti", "Difensore centrale"],
                "Esterno" => &["Esterno", "Attaccante"],
                _ => &["Attaccante", "Trequarti"],
            };
            ui.horizontal_wrapped(|ui| {
                for (k, v) in [
                    ("Nato", birth),
                    ("Altezza", format!("{height} cm")),
                    ("Peso", format!("{weight} kg")),
                    ("Piede", foot.to_string()),
                    ("Posizioni", positions.join(" · ")),
                ] {
                    ui.label(
                        RichText::new(format!("{k} {v}"))
                            .size(10.5)
                            .color(pal.muted),
                    );
                }
            });
            let mut badges = Vec::new();
            if Self::observed_level(&p, "Passaggio") >= 2
                && Self::observed_level(&p, "Lettura") >= 2
            {
                badges.push("regista");
            }
            if Self::observed_level(&p, "Dribbling") >= 2
                && Self::observed_level(&p, "Velocità") >= 2
            {
                badges.push("incursore");
            }
            if Self::observed_level(&p, "Marcatura") >= 2
                && Self::observed_level(&p, "Copertura") >= 2
            {
                badges.push("muro");
            }
            if badges.is_empty() {
                badges.push("ruolo difensivo");
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new("Archetipi").size(9.).color(pal.muted));
                for b in badges {
                    ui.label(RichText::new(b).size(9.).color(pal.accent));
                }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [
                    (PlayerTab::Profilo, "Profilo"),
                    (PlayerTab::Statistiche, "Statistiche"),
                    (PlayerTab::Allenamento, "Allenamento"),
                    (PlayerTab::Trasferimenti, "Trasferimenti"),
                    (PlayerTab::Contratto, "Contratto"),
                    (PlayerTab::Infortuni, "Infortuni"),
                ] {
                    if ui.selectable_label(self.card_tab == tab, label).clicked() {
                        self.card_tab = tab;
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| match self.card_tab {
                PlayerTab::Profilo => {
                    ui.columns(2, |cols| {
                        cols[0].columns(2, |sub| {
                            for (i, (name, items)) in GROUPS.iter().enumerate() {
                                sub[i % 2].vertical(|ui| {
                                    egui::Frame::new()
                                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                                        .corner_radius(10)
                                        .inner_margin(8)
                                        .show(ui, |ui| {
                                            ui.label(RichText::new(*name).strong());
                                            for attr in *items {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(*attr)
                                                            .size(10.5)
                                                            .color(pal.muted),
                                                    );
                                                    Self::dots(
                                                        ui,
                                                        Self::observed_level(&p, attr),
                                                        pal,
                                                    );
                                                });
                                            }
                                        });
                                });
                            }
                        });
                        cols[1].vertical(|ui| {
                            ui.label(RichText::new("Fasce").strong());
                            for l in LABEL {
                                ui.label(RichText::new(l).color(pal.muted));
                            }
                            ui.separator();
                            ui.label(RichText::new("Zone coperte").strong());
                            let (hr, _) = ui.allocate_exact_size(v2(138.0, 92.0), Sense::hover());
                            ui.painter().rect_stroke(
                                hr,
                                CornerRadius::same(7),
                                egui::Stroke::new(1.0_f32, pal.line),
                                egui::StrokeKind::Inside,
                            );
                            let zones: &[(f32, f32)] = match p.2 {
                                "Portiere" => &[(12.0, 40.0)],
                                "Terzino" => &[(22.0, 28.0), (22.0, 72.0)],
                                "Centrocampista" => &[(45.0, 50.0), (58.0, 34.0), (58.0, 66.0)],
                                "Esterno" => &[(62.0, 24.0), (62.0, 76.0)],
                                _ => &[(76.0, 40.0), (76.0, 60.0), (88.0, 50.0)],
                            };
                            for (x, y) in zones {
                                let center = p2(
                                    hr.min.x + hr.width() * x / 100.0,
                                    hr.min.y + hr.height() * y / 100.0,
                                );
                                ui.painter().circle_filled(
                                    center,
                                    18.0,
                                    rgba(pal.club.r(), pal.club.g(), pal.club.b(), 70),
                                );
                                ui.painter().circle_filled(center, 4.0, pal.club);
                            }
                            ui.separator();
                            ui.label(RichText::new("Fatti osservati").strong());
                            for (k, v) in [
                                ("Presenze", p.4.to_string()),
                                ("Minuti", p.5.to_string()),
                                ("Gol", p.6.to_string()),
                                ("Assist", p.7.to_string()),
                                ("Passaggi", format!("{}%", p.8)),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(k).color(pal.muted));
                                    ui.label(v);
                                });
                            }
                        });
                    });
                }
                PlayerTab::Statistiche => {
                    ui.columns(2, |cols| {
                        cols[0].vertical(|ui| {
                            for (name, items) in [
                                (
                                    "Possesso e costruzione",
                                    [
                                        ("Passaggi", p.4.to_string()),
                                        ("Passaggi completi", format!("{}%", p.8)),
                                        ("Progressivi", (p.4 / 3).to_string()),
                                    ],
                                ),
                                (
                                    "Attacco e finalizzazione",
                                    [
                                        ("Tiri", p.6.to_string()),
                                        ("Gol", p.6.to_string()),
                                        ("Assist", p.7.to_string()),
                                    ],
                                ),
                                (
                                    "Difesa e duelli",
                                    [
                                        ("Contrasti", (p.4 / 2).to_string()),
                                        ("Recuperi", (p.4 / 3).to_string()),
                                        ("Intercetti", (p.4 / 4).to_string()),
                                    ],
                                ),
                                (
                                    "Fisico e forma",
                                    [
                                        ("Minuti", p.5.to_string()),
                                        ("Presenze", p.4.to_string()),
                                        ("Passaggi", format!("{}%", p.8)),
                                    ],
                                ),
                            ] {
                                Self::panel(ui, name, &items, pal);
                            }
                        });
                        cols[1].vertical(|ui| {
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::new(180., 160.), Sense::hover());
                            let c = r.center();
                            let rad = 56.;
                            ui.painter().circle_stroke(
                                c,
                                rad,
                                egui::Stroke::new(1.0_f32, pal.line),
                            );
                            for k in 1..=4 {
                                ui.painter().circle_stroke(
                                    c,
                                    rad * k as f32 / 5.,
                                    egui::Stroke::new(1.0_f32, pal.line),
                                );
                            }
                            let vals =
                                [p.8, p.6 * 10, p.4 * 3, p.7 * 8, p.5 / 30, (p.9 * 22) as u32];
                            for (i, v) in vals.iter().enumerate() {
                                let a0 = (i as f32 * 60. - 90.).to_radians();
                                let a1 = ((i + 1) as f32 * 60. - 90.).to_radians();
                                let rr = rad * (*v as f32).clamp(4., 96.) / 100.;
                                ui.painter().line_segment(
                                    [c, p2(c.x + a0.cos() * rr, c.y + a0.sin() * rr)],
                                    egui::Stroke::new(2.0_f32, pal.club),
                                );
                                ui.painter().line_segment(
                                    [
                                        p2(c.x + a0.cos() * rr, c.y + a0.sin() * rr),
                                        p2(c.x + a1.cos() * rr, c.y + a1.sin() * rr),
                                    ],
                                    egui::Stroke::new(2.0_f32, pal.club),
                                );
                            }
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(self.card_history == 0, "Stagione")
                                    .clicked()
                                {
                                    self.card_history = 0;
                                }
                                if ui
                                    .selectable_label(self.card_history == 1, "Carriera")
                                    .clicked()
                                {
                                    self.card_history = 1;
                                }
                            });
                            let rows = if self.card_history == 0 {
                                vec![
                                    ("Partite", p.4.to_string()),
                                    ("Minuti", p.5.to_string()),
                                    ("Gol", p.6.to_string()),
                                    ("Assist", p.7.to_string()),
                                    ("Passaggi", format!("{}%", p.8)),
                                ]
                            } else {
                                vec![
                                    ("Partite", (p.4 * 2).to_string()),
                                    ("Minuti", (p.5 * 2).to_string()),
                                    ("Gol", (p.6 * 2).to_string()),
                                    ("Assist", (p.7 * 2).to_string()),
                                    ("Stagioni", "2".to_string()),
                                ]
                            };
                            Self::panel(ui, "Stagione e carriera", &rows, pal);
                        });
                    });
                }
                PlayerTab::Allenamento => {
                    let e = &mut self.card_edit[0];
                    let sessions = [
                        "Tattica con palla",
                        "Fisico",
                        "Video",
                        "Calci piazzati",
                        "Recupero",
                    ];
                    let loads = ["Basso", "Medio", "Alto"];
                    let goals = [
                        "Pressing alto",
                        "Blocco basso",
                        "Costruzione",
                        "Attacco rapido",
                    ];
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Allenamento generale").strong());
                            Self::edit_row(ui, "Seduta 10:00", &sessions, &mut e[0], pal);
                            Self::edit_row(ui, "Seduta 11:30", &sessions, &mut e[1], pal);
                            Self::edit_row(ui, "Seduta 14:30", &sessions, &mut e[2], pal);
                            Self::edit_row(ui, "Carico", &loads, &mut e[3], pal);
                            Self::edit_row(ui, "Obiettivo", &goals, &mut e[4], pal);
                        });
                    let micro = ["MD-5", "MD-4", "MD-3", "MD-2", "MD-1"];
                    let staff = ["M. Riva", "Vice allenatore", "S. Fonti"];
                    let rec = ["Regolare", "Ridotto"];
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Gestione dell'allenamento").strong());
                            Self::edit_row(ui, "Microciclo", &micro, &mut e[5], pal);
                            Self::edit_row(ui, "Responsabile", &staff, &mut e[6], pal);
                            Self::edit_row(ui, "Recupero", &rec, &mut e[7], pal);
                        });
                }
                PlayerTab::Trasferimenti => {
                    let e = &mut self.card_edit[1];
                    let states = [
                        "Nessuna offerta",
                        "Offerta ricevuta",
                        "Trattativa",
                        "Accordo",
                    ];
                    let clubs = [
                        "Nessuno",
                        "Real Valcastello",
                        "Inter",
                        "Juventus",
                        "Milan",
                        "Lazio",
                    ];
                    let willing = ["No", "Indifferente", "Sì", "Molto"];
                    let why = ["Serenità", "Ambizione", "Stipendio", "Legame"];
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Stato trasferimento").strong());
                            Self::edit_row(ui, "Stato", &states, &mut e[0], pal);
                            Self::edit_row(ui, "Club interessati", &clubs, &mut e[1], pal);
                            Self::edit_row(
                                ui,
                                "Fonte",
                                &["Direttore sportivo", "Agente", "Osservatore"],
                                &mut e[2],
                                pal,
                            );
                        });
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Situazione psicologica").strong());
                            Self::edit_row(ui, "Vuole trasferirsi", &willing, &mut e[3], pal);
                            Self::edit_row(ui, "Club preferito", &clubs, &mut e[4], pal);
                            Self::edit_row(ui, "Motivo", &why, &mut e[5], pal);
                            Self::edit_row(
                                ui,
                                "Fiducia",
                                &["Stabile", "In calo", "Rottura"],
                                &mut e[6],
                                pal,
                            );
                        });
                }
                PlayerTab::Contratto => {
                    let e = &mut self.card_edit[2];
                    let expiry = ["30/06/2027", "30/06/2028", "30/06/2029"];
                    let money = ["—", "18k", "24k"];
                    let role = ["Titolare", "Rotazione", "Riserva"];
                    let rank = ["Leader", "Tra i leader", "Giovane"];
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Specifiche del contratto").strong());
                            Self::edit_row(ui, "Scadenza", &expiry, &mut e[0], pal);
                            Self::edit_row(ui, "Stipendio", &money, &mut e[1], pal);
                            Self::edit_row(ui, "Clausola", &money, &mut e[2], pal);
                            Self::edit_row(
                                ui,
                                "Agente",
                                &["Studio Moretti", "Indipendente", "Nessuno"],
                                &mut e[3],
                                pal,
                            );
                        });
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Bonus e situazione in squadra").strong());
                            Self::edit_row(ui, "Bonus gol", &money, &mut e[4], pal);
                            Self::edit_row(ui, "Ruolo", &role, &mut e[5], pal);
                            Self::edit_row(ui, "Gerarchia", &rank, &mut e[6], pal);
                            Self::edit_row(
                                ui,
                                "Rapporto coach",
                                &["Ottimo", "Buono", "Critico"],
                                &mut e[7],
                                pal,
                            );
                        });
                }
                PlayerTab::Infortuni => {
                    let e = &mut self.card_edit[3];
                    let status = ["Disponibile", "In recupero", "Limitato"];
                    let injury = ["Nessuno", "Caviglia", "Muscolare"];
                    let days = ["0", "7", "12", "21"];
                    let doc = ["Idoneo", "Con limitazioni", "Non idoneo"];
                    let cond = ["Carico sostenibile", "Ridurre sprint", "Aumento graduale"];
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Stato fisico e infortuni").strong());
                            Self::edit_row(ui, "Stato attuale", &status, &mut e[0], pal);
                            Self::edit_row(ui, "Ultimo infortunio", &injury, &mut e[1], pal);
                            Self::edit_row(ui, "Giorni fuori", &days, &mut e[2], pal);
                            Self::edit_row(
                                ui,
                                "Recidive",
                                &["Nessuna", "Una", "Due"],
                                &mut e[3],
                                pal,
                            );
                        });
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0_f32, pal.line))
                        .corner_radius(10)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Report sanitario").strong());
                            Self::edit_row(ui, "Fisioterapista", &cond, &mut e[4], pal);
                            Self::edit_row(ui, "Medico", &doc, &mut e[5], pal);
                            Self::edit_row(ui, "Scienziato", &cond, &mut e[6], pal);
                            Self::edit_row(
                                ui,
                                "Prossimo controllo",
                                &["Domani", "Dopo partita", "Fine settimana"],
                                &mut e[7],
                                pal,
                            );
                        });
                }
            });
        });
        self.card_rect = shown.map(|r| r.response.rect);
        self.card_pos = new_pos;
        if close_now {
            open = false;
        }
        if !open {
            self.card_player = None;
        }
    }

    fn portrait(ui: &mut egui::Ui, r: Rect, id: u32, pal: Palette) {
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
                p.circle_filled(p2(head.x - 8., head.y - 8.), 8., hair);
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

    fn tablet(&mut self, ctx: &egui::Context, pal: Palette) {
        if !self.tablet_open {
            return;
        }
        let view_pal = pal.view();
        let size = self.tablet_size;
        let mut open = true;
        let mut close_now = false;
        let current = self.tablet_pos;
        let mut new_pos = current;
        let mut window = egui::Window::new("Partita · tablet")
            .open(&mut open)
            .title_bar(false)
            .movable(false)
            .resizable(false)
            .frame(Self::window_frame(pal))
            .fixed_size(size);
        if let Some(p) = current {
            window = window.current_pos(p);
        }
        let shown = window.show(ctx, |ui| {
            let area = ui.available_rect_before_wrap();
            let mut tab_size = size;
            new_pos = self.drag_window(ui, 9, area, current, &mut tab_size, None);
            self.tablet_size = tab_size;
            let (_, resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::click());
            if resp.double_clicked() {
                close_now = true;
            }
            let tab_outer = self
                .tablet_rect
                .unwrap_or_else(|| Rect::from_min_size(area.min, tab_size));
            Self::resize_handle(ui, tab_outer, pal);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Alessio Marini").strong());
                let (home, away) = self.view.score();
                ui.label(
                    RichText::new(format!("{} · {home} – {away}", self.view.clock()))
                        .strong()
                        .size(14.),
                );
            });
            ui.separator();
            self.view
                .paint(ui, ui.available_rect_before_wrap(), &view_pal);
            ui.separator();
            ui.horizontal(|ui| {
                let play = if self.view.is_playing() {
                    "❚❚ Pausa"
                } else {
                    "▶ Gioca"
                };
                if ui.button(play).clicked() {
                    self.view.toggle();
                }
                for (i, label) in ["x1", "x4", "x16"].iter().enumerate() {
                    if ui
                        .selectable_label(self.tablet_speed == i, *label)
                        .clicked()
                    {
                        self.tablet_speed = i;
                        let target = [1.0_f64, 4.0, 16.0][i];
                        for _ in 0..4 {
                            if (self.view.speed() - target).abs() < 0.1 {
                                break;
                            }
                            self.view.cycle_speed();
                        }
                    }
                }
                let follow = if self.view.is_following() {
                    "◉ Segui palla"
                } else {
                    "○ Camera libera"
                };
                if ui.button(follow).clicked() {
                    self.view.follow_ball();
                }
                if ui.button("Telecamera").clicked() {
                    let t = if self.view.tilt() > 0. { 0. } else { 45. };
                    self.view.set_tilt(t);
                }
                if ui.button("Panchina").clicked() {
                    self.detail = Some((
                        "Panchina".into(),
                        "Cambi con il loro tick (input della partita).".into(),
                    ));
                }
                if ui.button("Istruzioni").clicked() {
                    self.detail = Some((
                        "Istruzioni".into(),
                        "Istruzioni rapide integrate nella cornice del tablet.".into(),
                    ));
                }
            });
        });
        self.tablet_rect = shown.map(|r| r.response.rect);
        self.tablet_pos = new_pos;
        if close_now {
            open = false;
        }
        if !open {
            self.tablet_open = false;
        }
    }
}

/// The agenda as the Posta sheet tells it, in Italian (ADR-129): for each
/// item when, what, and the detail; the open decisions first, then the news.
fn agenda_lines(c: &Career) -> Vec<(String, String, String)> {
    let club_name = |id: u32| {
        c.clubs()
            .into_iter()
            .find(|k| k.id == id)
            .map_or_else(|| format!("club {id}"), |k| k.name)
    };
    let squad = c.squad();
    let man = |id: u32| {
        squad
            .iter()
            .find(|m| m.id == id)
            .map_or_else(|| format!("n. {id}"), |m| m.name.clone())
    };
    let agenda = c.agenda();
    let mut out = Vec::new();
    for d in &agenda.open {
        match d {
            Decision::Lineup { fixture, left, .. } => {
                let why: Vec<String> = left
                    .iter()
                    .map(|l| {
                        let w = match l.why {
                            Absence::Banned => "squalificato".to_string(),
                            Absence::Injured => "infortunato".to_string(),
                            Absence::Rested => {
                                format!("a riposo, stanchezza {:.0}%", l.tired * 100.0)
                            }
                        };
                        format!("{} ({w})", man(l.player))
                    })
                    .collect();
                let detail = if why.is_empty() {
                    "Il vice propone gli undici dell'ultima partita.".to_string()
                } else {
                    format!(
                        "Il vice propone la sua formazione; fuori: {}.",
                        why.join(", ")
                    )
                };
                out.push((
                    format!("entro il giorno {}", fixture.day),
                    format!(
                        "Formazione: {} – {}",
                        club_name(fixture.home),
                        club_name(fixture.away)
                    ),
                    detail,
                ));
            }
        }
    }
    for n in &agenda.news {
        let (what, detail) = match n {
            News::Result(f) => {
                let (h, a) = f.score.unwrap_or((0, 0));
                (
                    "Risultato".to_string(),
                    format!("{} {h} – {a} {}", club_name(f.home), club_name(f.away)),
                )
            }
            News::Injury {
                player, back_on, ..
            } => (
                "Staff medico".to_string(),
                format!(
                    "{} è infortunato, rientra il giorno {back_on}.",
                    man(*player)
                ),
            ),
            News::Ban {
                player, matches, ..
            } => (
                "Disciplina".to_string(),
                format!("{} è squalificato per {matches} partite.", man(*player)),
            ),
        };
        out.push((format!("giorno {}", n.day()), what, detail));
    }
    if out.is_empty() {
        out.push((
            format!("giorno {}", c.day()),
            "Niente da decidere".to_string(),
            String::new(),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Posta sheet tells the career's agenda (ADR-129): the line-up
    /// first, with the two clubs' names; once accepted and played, the
    /// result.
    #[test]
    fn the_posta_tells_the_agenda() {
        let mut c = Career::new(Pack::v1(), 42, 0).expect("career");
        let lines = agenda_lines(&c);
        assert!(lines[0].1.starts_with("Formazione: "), "{lines:?}");
        let proposal = c.proposal().expect("a proposal");
        c.give_lineup(&proposal.places, proposal.block, proposal.width)
            .expect("taken");
        while !c.agenda().news.iter().any(|n| matches!(n, News::Result(_))) {
            c.run_until(StopOn::default()).expect("runs");
            if let Some(Decision::Lineup { proposal, .. }) = c.agenda().open.first().cloned() {
                c.give_lineup(&proposal.places, proposal.block, proposal.width)
                    .expect("taken");
            }
        }
        assert!(
            agenda_lines(&c).iter().any(|l| l.1 == "Risultato"),
            "{:?}",
            agenda_lines(&c)
        );
    }
    #[test]
    fn the_shell_reads_real_facts() {
        let c = Career::new(Pack::v1(), 42, 0).expect("career");
        assert_ne!(c.squad().len(), 0);
    }
    #[test]
    fn bands_are_inside_the_scale() {
        for p in PLAYERS {
            for (_, items) in GROUPS {
                for a in items {
                    assert!(GuiApp::observed_level(&p, a) < 4);
                }
            }
        }
    }
}
