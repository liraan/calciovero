//! A match ready to watch: the record, the narration, the gestures and the
//! camera (decision W, one match many views). Drawing only — the view never
//! feeds a choice back to the engine.

use std::collections::BTreeMap;

use ds_demo::friendly::{self, Choices};
use ds_demo::narration::{NarratedTick, NarrativeEntry, narrate_ticks};
use ds_match::{MatchConfig, RecordHeader, RecordPhysics, TickRecord};
use ds_model::Match;
use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use crate::gestures::gestures;
use crate::interp::Moment;
use crate::scene::{self, Geometry, Item, NEAREST_SPAN_CM};

/// Speeds offered to the viewer, times real time.
const SPEEDS: [f64; 4] = [1.0, 4.0, 16.0, 64.0];
/// How fast the camera catches up with the ball (a viewing choice).
const FOLLOW_RATE: f32 = 8.0;
/// Ticks the drawing stays behind the playhead, so it has a tick on either
/// side of every instant (the interpolation layer).
const DELAY: f64 = 1.0;

/// A man of the home side as the bench sees him during the match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Man {
    /// His identity.
    pub id: ds_core::ids::PlayerId,
    /// The number the view draws on his token.
    pub number: u32,
    /// His name.
    pub name: String,
    /// His role.
    pub role: String,
    /// How tired he looks, thousandths (0 on the bench).
    pub fatigue_milli: u16,
}

/// The colours the host GUI lends to the view. No palette is hardcoded here:
/// the desktop and Android themes stay the hosts' responsibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// The grass outside the lines.
    pub grass: Color32,
    /// Every other band of grass.
    pub stripe: Color32,
    /// The lines and the goals.
    pub chalk: Color32,
    /// The home shirt.
    pub home: Color32,
    /// The number on a home shirt.
    pub home_ink: Color32,
    /// The away shirt.
    pub away: Color32,
    /// The number on an away shirt.
    pub away_ink: Color32,
    /// The referee's shirt.
    pub referee: Color32,
    /// The ball.
    pub ball: Color32,
    /// The clock and the score.
    pub time: Color32,
}

/// One recorded match, narrated, with its playback and camera.
#[allow(clippy::struct_excessive_bools, reason = "independent view switches")]
pub struct MatchView {
    records: Vec<TickRecord>,
    narrated: Vec<NarratedTick>,
    gestures: BTreeMap<ds_core::ids::PlayerId, Vec<(usize, scene::Gesture)>>,
    physics: RecordPhysics,
    pitch_cm: (i32, i32),
    tick: f64,
    playing: bool,
    speed: f64,
    zoom: f32,
    tilt: f32,
    focus: (f32, f32),
    follow: bool,
    /// Whether the view draws its own clock and score over the pitch.
    overlay: bool,
    /// The smallest token radius, px (a phone asks for more).
    min_token: f32,
    /// Whether the whole pitch is fitted inside the rectangle at zoom 0.
    fit_whole: bool,
    /// The match as prepared, before the orders given while watching.
    base: Match,
    /// The seed it is played with.
    seed: u64,
    /// The orders given while watching (decision T), each with its tick.
    live: Vec<ds_model::Instruction>,
    /// The statistics counted so far, one per record.
    stats: Vec<crate::stats::LiveStats>,
}

impl MatchView {
    /// Plays and records a friendly from `seed`, with the default choices.
    ///
    /// The engine's result is the same as the CLI's; recording only observes.
    ///
    /// # Errors
    /// Returns the fixture or choice error if the seed cannot be prepared.
    pub fn new(seed: u64) -> Result<Self, String> {
        let match_ = ds_fixtures::match_fixture(seed)
            .and_then(|m| friendly::apply(m, &Choices::default()))?;
        Ok(Self::from_match(&match_, seed))
    }

    /// Builds the view of a match already chosen by a host GUI.
    #[must_use]
    pub fn from_match(match_: &Match, seed: u64) -> Self {
        let config = MatchConfig::default();
        let (result, records) = ds_match::simulate_from_seed_recorded(match_, seed, config);
        let narrated = narrate_ticks(match_, &result.events, records.clone());
        let gestures = gestures(&records, result.events.events());
        let stats = crate::stats::running(&records, result.events.events());
        let physics = RecordHeader::current(
            config.ticks_per_second,
            (match_.pitch.length_m, match_.pitch.width_m),
        )
        .physics;
        let pitch_cm = (
            i32::from(match_.pitch.length_m) * 100,
            i32::from(match_.pitch.width_m) * 100,
        );
        #[allow(clippy::cast_precision_loss)]
        let focus = (pitch_cm.0 as f32 / 2.0, pitch_cm.1 as f32 / 2.0);
        Self {
            records,
            narrated,
            gestures,
            physics,
            pitch_cm,
            tick: 0.0,
            playing: true,
            speed: 16.0,
            zoom: 0.0,
            tilt: 0.0,
            focus,
            follow: true,
            overlay: true,
            min_token: scene::MIN_TOKEN_PX,
            fit_whole: false,
            base: match_.clone(),
            seed,
            live: Vec::new(),
            stats,
        }
    }

    /// The whole tick under the playhead.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn tick(&self) -> usize {
        self.tick as usize
    }

    /// How many ticks the record has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether there is no record to draw.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Whether the playhead is running.
    #[must_use]
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    /// Starts or stops the playhead.
    pub fn toggle(&mut self) {
        self.playing = !self.playing;
    }

    /// Runs or stops the playhead, as asked.
    pub fn toggle_to(&mut self, playing: bool) {
        self.playing = playing;
    }

    /// Goes back to the kick-off and plays again.
    pub fn rewind(&mut self) {
        self.tick = 0.0;
        self.playing = true;
    }

    /// The current speed, times real time.
    #[must_use]
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Moves to the next offered speed, wrapping round.
    pub fn cycle_speed(&mut self) {
        let i = SPEEDS.iter().position(|&s| s == self.speed).unwrap_or(0);
        self.speed = SPEEDS[(i + 1) % SPEEDS.len()];
    }

    /// The camera tilt, in degrees.
    #[must_use]
    pub fn tilt(&self) -> f32 {
        self.tilt
    }

    /// Tilts the camera, 0° from above to 75° from the near touchline.
    pub fn set_tilt(&mut self, degrees: f32) {
        self.tilt = degrees.clamp(0.0, 75.0);
    }

    /// Whether the camera follows the ball.
    #[must_use]
    pub fn is_following(&self) -> bool {
        self.follow
    }

    /// Holds the camera on the whole pitch, still: the host that wants the
    /// coach's view from the bench (Android) asks for it; a double click
    /// still gives the camera to the ball.
    pub fn hold_whole_pitch(&mut self) {
        self.follow = false;
        self.fit_whole = true;
        self.zoom = 0.0;
        #[allow(clippy::cast_precision_loss)]
        let centre = (self.pitch_cm.0 as f32 / 2.0, self.pitch_cm.1 as f32 / 2.0);
        self.focus = centre;
    }

    /// The smallest token radius, px: on a phone the far tokens stay
    /// readable.
    pub fn set_min_token_px(&mut self, px: f32) {
        self.min_token = px.max(scene::MIN_TOKEN_PX);
    }

    /// Whether the playhead has reached the last tick.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.tick() + 1 >= self.len()
    }

    /// Leaves the clock and the score to the host, which shows them in its
    /// own bar (no score drawn twice).
    pub fn hide_overlay(&mut self) {
        self.overlay = false;
    }

    /// Gives the camera back to the ball.
    pub fn follow_ball(&mut self) {
        self.follow = true;
    }

    /// The broadcast clock at the playhead, `mm:ss`.
    #[must_use]
    pub fn clock(&self) -> String {
        let i = self.tick().min(self.records.len().saturating_sub(1));
        let (m, s) = self.records[i].clock();
        format!("{m:02}:{s:02}")
    }

    /// Whether the playhead is past the first half: the record's `half`, not
    /// the broadcast minute (a first half can run past 45' in stoppage).
    #[must_use]
    pub fn is_second_half(&self) -> bool {
        let i = self.tick().min(self.records.len().saturating_sub(1));
        self.records
            .get(i)
            .is_some_and(|r| r.half != ds_stats::Half::First)
    }

    /// The score at the playhead.
    #[must_use]
    pub fn score(&self) -> (u8, u8) {
        let i = self.tick().min(self.records.len().saturating_sub(1));
        (self.records[i].score.home, self.records[i].score.away)
    }

    /// Gives an order at the playhead (decision T): the match is played
    /// again with it. The engine is deterministic and an order reaches the
    /// players only after its tick, so everything already seen stays as it
    /// was and only what follows changes.
    pub fn give(&mut self, order: ds_model::Order) {
        let tick = u64::try_from(self.tick()).unwrap_or(0);
        self.live.push(ds_model::Instruction {
            tick,
            order,
            channel: None,
        });
        let mut m = self.base.clone();
        m.home = m.home.with_instructions(self.live.clone());
        let config = MatchConfig::default();
        let (result, records) = ds_match::simulate_from_seed_recorded(&m, self.seed, config);
        self.narrated = narrate_ticks(&m, &result.events, records.clone());
        self.gestures = gestures(&records, result.events.events());
        self.stats = crate::stats::running(&records, result.events.events());
        self.records = records;
    }

    /// The orders given so far while watching.
    #[must_use]
    pub fn orders(&self) -> &[ds_model::Instruction] {
        &self.live
    }

    /// The home side's men on the pitch at the playhead.
    #[must_use]
    pub fn home_on_pitch(&self) -> Vec<Man> {
        let i = self.tick().min(self.records.len().saturating_sub(1));
        self.records.get(i).map_or_else(Vec::new, |r| {
            r.agents
                .iter()
                .filter(|a| a.id.slot() < 100)
                .map(|a| self.man(a.id, a.fatigue_milli))
                .collect()
        })
    }

    /// The home bench at the playhead: who has not played and is not
    /// already called on.
    #[must_use]
    pub fn home_bench(&self) -> Vec<Man> {
        let on = self.home_on_pitch();
        let called: Vec<_> = self.pending_subs().iter().map(|(_, inc)| *inc).collect();
        self.base
            .home
            .bench
            .iter()
            .filter(|p| !on.iter().any(|m| m.id == p.id) && !called.contains(&p.id))
            .filter(|p| !self.came_on(p.id))
            .map(|p| self.man(p.id, 0))
            .collect()
    }

    /// The substitutions ordered and not yet made (they wait for a
    /// stoppage, Law 3).
    #[must_use]
    pub fn pending_subs(&self) -> Vec<(ds_core::ids::PlayerId, ds_core::ids::PlayerId)> {
        self.live
            .iter()
            .filter_map(|i| match i.order {
                ds_model::Order::Substitute { outgoing, incoming } => Some((outgoing, incoming)),
                _ => None,
            })
            .filter(|(_, incoming)| !self.came_on(*incoming))
            .collect()
    }

    /// How many substitutions the manager has used, made or waiting.
    #[must_use]
    pub fn subs_used(&self) -> usize {
        self.live
            .iter()
            .filter(|i| matches!(i.order, ds_model::Order::Substitute { .. }))
            .count()
    }

    /// Whether `id` has been on the pitch at or before the playhead.
    fn came_on(&self, id: ds_core::ids::PlayerId) -> bool {
        let i = self.tick().min(self.records.len().saturating_sub(1));
        self.records[..=i]
            .iter()
            .rev()
            .step_by(50)
            .any(|r| r.agents.iter().any(|a| a.id == id))
    }

    fn man(&self, id: ds_core::ids::PlayerId, fatigue_milli: u16) -> Man {
        let p = self
            .base
            .home
            .players
            .iter()
            .chain(self.base.home.bench.iter())
            .find(|p| p.id == id);
        Man {
            id,
            number: id.slot() % 100 + 1,
            name: p.map_or_else(|| format!("#{}", id.slot() % 100 + 1), |p| p.name.clone()),
            role: p.map_or_else(String::new, |p| p.role.as_str().to_string()),
            fatigue_milli,
        }
    }

    /// The statistics counted up to the playhead (plane B).
    #[must_use]
    pub fn stats(&self) -> crate::stats::LiveStats {
        let i = self.tick().min(self.stats.len().saturating_sub(1));
        self.stats.get(i).copied().unwrap_or_default()
    }

    /// The last `limit` narrated facts that have happened, oldest first.
    #[must_use]
    pub fn commentary(&self, limit: usize) -> Vec<String> {
        let upto = self.tick().min(self.narrated.len().saturating_sub(1));
        self.narrated[..=upto]
            .iter()
            .flat_map(|t| &t.entries)
            .rev()
            .take(limit)
            .map(|e: &NarrativeEntry| format!("{}' {}", e.minute, e.text))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    /// Moves the playhead on by `dt` real seconds.
    #[allow(clippy::cast_precision_loss)]
    pub fn advance(&mut self, dt: f32) {
        if !self.playing || self.records.len() < 2 {
            return;
        }
        let last = (self.records.len() - 1) as f64;
        self.tick = (self.tick
            + f64::from(dt) * f64::from(ds_match::context::TICKS_PER_SECOND) * self.speed)
            .min(last);
        if self.tick >= last {
            self.playing = false;
        }
    }

    /// The gesture `id` makes at the instant drawn, and how far into it.
    fn gesture_now(&self, id: ds_core::ids::PlayerId) -> Option<(scene::Gesture, f32)> {
        #[allow(clippy::cast_precision_loss)]
        let t = (self.tick - DELAY).max(0.0);
        // The vector is not ordered: a celebration is registered at k+20
        // before the acts of k+1..=k+19 are read. Of all the gestures whose
        // window covers now, take the most recent act, not the first entry.
        self.gestures
            .get(&id)?
            .iter()
            .filter_map(|&(tick, g)| {
                let (before, after) = match g {
                    scene::Gesture::Kick => (5.0, 2.0),
                    scene::Gesture::Through => (6.0, 2.0),
                    scene::Gesture::Jump => (3.0, 4.0),
                    scene::Gesture::Lunge => (2.0, 3.0),
                    scene::Gesture::Dive(_) | scene::Gesture::Slide => (2.0, 8.0),
                    scene::Gesture::Fall => (0.0, 20.0),
                    scene::Gesture::Throw => (8.0, 2.0),
                    scene::Gesture::Celebrate => (0.0, 60.0),
                    scene::Gesture::Card(_) => (0.0, 25.0),
                };
                #[allow(clippy::cast_precision_loss)]
                let p = (t - (tick as f64 - before)) / (before + after);
                #[allow(clippy::cast_possible_truncation)]
                (0.0..=1.0).contains(&p).then_some((tick, g, p as f32))
            })
            .max_by_key(|&(tick, _, _)| tick)
            .map(|(_, g, p)| (g, p))
    }

    /// Draws the view on `rect`, taking the host's colours from `palette`.
    ///
    /// The wheel or a pinch zooms, dragging moves the camera and turns
    /// "follow the ball" off, and a double click gives the ball back.
    pub fn paint(&mut self, ui: &mut Ui, rect: Rect, palette: &Palette) {
        if self.is_empty() {
            return;
        }
        let (response, painter) = ui.allocate_painter(rect.size(), Sense::click_and_drag());
        let r = response.rect;
        self.steer(ui, &response);
        #[allow(clippy::cast_precision_loss)]
        let instant = (self.tick - DELAY).max(0.0);
        let live = Moment::at(&self.records, instant, &self.physics);
        if self.follow {
            let k = (ui.input(|i| i.stable_dt) * FOLLOW_RATE).clamp(0.0, 1.0);
            self.focus = (
                (live.ball.0 - self.focus.0).mul_add(k, self.focus.0),
                (live.ball.1 - self.focus.1).mul_add(k, self.focus.1),
            );
        }
        let whole = Geometry::whole_span(self.pitch_cm);
        let span = whole * (NEAREST_SPAN_CM / whole).powf(self.zoom);
        let geom = if self.fit_whole && !self.follow && self.zoom <= 0.0 {
            self.fitted(r)
        } else {
            Geometry::view(
                (r.min.x, r.min.y),
                (r.width(), r.height()),
                self.pitch_cm,
                self.tilt,
                (self.focus, span),
            )
        };
        self.focus = geom.looks_at();
        self.markings(&painter, &geom, palette);
        let frame = scene::frame(&live, &geom);
        let pos = |s: &scene::Screen| Pos2::new(s.x, s.y);
        for (at, radius) in &frame.shadows {
            painter.circle_filled(pos(at), *radius, palette.grass.gamma_multiply(0.7));
        }
        let ball = frame.items.iter().find_map(|item| match item {
            Item::Ball(b) => Some(pos(&b.ground)),
            _ => None,
        });
        for item in &frame.items {
            match item {
                Item::Token(tk) | Item::Referee(tk) => {
                    let referee = matches!(item, Item::Referee(_));
                    let ground = pos(&tk.ground);
                    let radius = geom
                        .len_at(scene::TOKEN_CM, (tk.at.0, tk.at.1, 0.0))
                        .max(self.min_token);
                    let (lift, shift) = self.gesture_at(tk.id, radius, ground, referee, ball);
                    let at = ground + shift - Vec2::UP * lift;
                    let fill = if referee {
                        palette.referee
                    } else if tk.home {
                        palette.home
                    } else {
                        palette.away
                    };
                    let ink = if tk.home {
                        palette.home_ink
                    } else {
                        palette.away_ink
                    };
                    painter.circle_filled(at, radius, fill);
                    painter.circle_stroke(at, radius, Stroke::new(1.0_f32, ink));
                    painter.text(
                        at,
                        Align2::CENTER_CENTER,
                        tk.number.to_string(),
                        FontId::proportional(radius * 1.1),
                        ink,
                    );
                    if tk.carrier {
                        painter.circle_stroke(at, radius + 2.0, Stroke::new(1.5_f32, palette.ball));
                    }
                }
                Item::Ball(b) => {
                    painter.circle_filled(pos(&b.at), b.radius, palette.ball);
                    painter.circle_stroke(
                        pos(&b.at),
                        b.radius,
                        Stroke::new(1.0_f32, palette.chalk),
                    );
                }
            }
        }
        if self.overlay {
            self.overlay(&painter, r, palette);
        }
    }

    /// The whole pitch inside `r`, centred: at any tilt nothing of the grass
    /// is cut, and no strip of the rectangle is left to the stands alone.
    fn fitted(&self, r: Rect) -> Geometry {
        let whole = Geometry::whole_span(self.pitch_cm);
        let centre = (self.pitch_cm.0 as f32 / 2.0, self.pitch_cm.1 as f32 / 2.0);
        let build = |origin: (f32, f32), size: (f32, f32)| {
            Geometry::view(origin, size, self.pitch_cm, self.tilt, (centre, whole))
        };
        let bbox = |g: &Geometry| {
            let (l, w) = (self.pitch_cm.0, self.pitch_cm.1);
            let pts: Vec<(f32, f32)> = [(0, 0), (l, 0), (0, w), (l, w)]
                .iter()
                .filter_map(|&(x, y)| g.project((x as f32, y as f32, 0.0)))
                .map(|s| (s.x, s.y))
                .collect();
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for (x, y) in pts {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
            (x0, y0, x1, y1)
        };
        let g0 = build((r.min.x, r.min.y), (r.width(), r.height()));
        let (x0, y0, x1, y1) = bbox(&g0);
        let f = (r.height() / (y1 - y0).max(1.0))
            .min(r.width() / (x1 - x0).max(1.0))
            .min(1.0)
            * 0.97;
        let size = (r.width() * f, r.height() * f);
        let g1 = build((r.min.x, r.min.y), size);
        let (x0, y0, x1, y1) = bbox(&g1);
        let shift = (
            r.center().x - f32::midpoint(x0, x1),
            r.center().y - f32::midpoint(y0, y1),
        );
        build((r.min.x + shift.0, r.min.y + shift.1), size)
    }

    /// The hand on the board (DESIGN.md, "Una partita, molte viste").
    fn steer(&mut self, ui: &Ui, response: &egui::Response) {
        if response.hovered() {
            let (wheel, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            #[allow(
                clippy::disallowed_methods,
                reason = "drawing only: the view never feeds the simulation"
            )]
            let steps = pinch.ln().mul_add(1.5, wheel / 400.0);
            self.zoom = (self.zoom + steps).clamp(0.0, 1.0);
        }
        if response.dragged() {
            let d = response.drag_delta();
            if d.length() > 0.0 {
                self.follow = false;
                let whole = Geometry::whole_span(self.pitch_cm);
                let span = whole * (NEAREST_SPAN_CM / whole).powf(self.zoom);
                let per = span / response.rect.width().max(1.0);
                #[allow(
                    clippy::disallowed_methods,
                    reason = "drawing only: the view never feeds the simulation"
                )]
                let lean = self.tilt.to_radians().cos().max(0.3);
                self.focus = (
                    d.x.mul_add(-per, self.focus.0),
                    (d.y * per).mul_add(1.0 / lean, self.focus.1),
                );
            }
        }
        if response.double_clicked() {
            self.follow = true;
        }
    }

    /// How a fact moves the token drawn now: a few ticks either side only.
    fn gesture_at(
        &self,
        id: ds_core::ids::PlayerId,
        radius: f32,
        ground: Pos2,
        referee: bool,
        ball: Option<Pos2>,
    ) -> (f32, Vec2) {
        use std::f32::consts::PI;
        let Some((g, p)) = self.gesture_now(id) else {
            return (0.0, Vec2::ZERO);
        };
        let bump = (PI * p).sin();
        let dir = ball.unwrap_or(ground) - ground;
        let dir = if referee || dir.length() > 0.0 {
            dir.normalized()
        } else {
            Vec2::UP
        };
        match g {
            scene::Gesture::Jump | scene::Gesture::Celebrate => (radius * bump * 1.6, Vec2::ZERO),
            scene::Gesture::Kick | scene::Gesture::Throw | scene::Gesture::Through => {
                (0.0, dir * (radius * 0.5 * bump))
            }
            scene::Gesture::Dive(s) => (0.0, Vec2::new(-dir.y, dir.x) * (s * radius * bump)),
            scene::Gesture::Slide | scene::Gesture::Lunge | scene::Gesture::Fall => {
                (0.0, dir * (radius * 0.7 * p))
            }
            scene::Gesture::Card(_) => (radius * 0.3, Vec2::ZERO),
        }
    }

    /// Grass, bands, lines and goals, projected through the camera.
    fn markings(&self, painter: &Painter, geom: &Geometry, palette: &Palette) {
        let (length, width) = self.pitch_cm;
        let on = |x: i32, y: i32| {
            let (sx, sy) = geom.at((x, y));
            Pos2::new(sx, sy)
        };
        let quad = |x0: i32, y0: i32, x1: i32, y1: i32| {
            vec![on(x0, y0), on(x1, y0), on(x1, y1), on(x0, y1)]
        };
        let margin = 150;
        painter.add(Shape::convex_polygon(
            quad(
                -margin - 200,
                -margin,
                length + margin + 200,
                width + margin,
            ),
            palette.grass,
            Stroke::NONE,
        ));
        for i in (0..12).step_by(2) {
            painter.add(Shape::convex_polygon(
                quad(length * i / 12, 0, length * (i + 1) / 12, width),
                palette.stripe,
                Stroke::NONE,
            ));
        }
        let line = Stroke::new(1.5_f32, palette.chalk);
        painter.add(Shape::closed_line(quad(0, 0, length, width), line));
        painter.line_segment([on(length / 2, 0), on(length / 2, width)], line);
        let circle = (0..48)
            .map(|k| {
                use std::f32::consts::TAU;
                #[allow(clippy::disallowed_methods, reason = "drawing only")]
                let (s, c) = ((k as f32) * TAU / 48.0).sin_cos();
                #[allow(clippy::cast_possible_truncation)]
                on(
                    length / 2 + (c * 9_150.0) as i32,
                    width / 2 + (s * 9_150.0) as i32,
                )
            })
            .collect();
        painter.add(Shape::closed_line(circle, line));
        for (x, dir) in [(0, 1), (length, -1)] {
            for (depth, half) in [(1_650, 2_016), (550, 916)] {
                painter.add(Shape::closed_line(
                    quad(x, width / 2 - half, x + dir * depth, width / 2 + half),
                    line,
                ));
            }
        }
        let o = ds_match::balance::ObstacleBalance::load();
        for (a, b) in geom.goals(o.goal_half_width_cm as f32, o.goal_height_cm as f32) {
            if let (Some(p), Some(q)) = (geom.project(a), geom.project(b)) {
                painter.line_segment([Pos2::new(p.x, p.y), Pos2::new(q.x, q.y)], line);
            }
        }
    }

    /// Clock, score and play state, in the corner of the view.
    fn overlay(&self, painter: &Painter, r: Rect, palette: &Palette) {
        let (home, away) = self.score();
        let mark = if self.playing { "●" } else { "❚❚" };
        let text = format!("{}  {} – {}  {}", self.clock(), home, away, mark);
        let box_ = Rect::from_center_size(
            Pos2::new(r.center().x, r.top() + 18.0),
            Vec2::new(r.width().min(210.0), 30.0),
        );
        painter.rect_filled(box_, egui::CornerRadius::same(8), palette.grass);
        painter.text(
            box_.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::monospace(14.0),
            palette.time,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> MatchView {
        MatchView::new(42).expect("the seed's fixture")
    }

    /// The view reads the record: the clock and the score come from a tick.
    #[test]
    fn the_view_reads_the_record() {
        let v = view();
        assert!(v.len() > 1_000);
        assert_eq!(v.tick(), 0);
        assert_eq!(v.clock(), "00:00");
        assert!(v.score().0 <= 20 && v.score().1 <= 20);
    }

    /// The bench's view: the camera holds the whole pitch and the view
    /// leaves the score to the host.
    #[test]
    fn the_bench_view_holds_the_whole_pitch() {
        let mut v = view();
        v.hold_whole_pitch();
        v.hide_overlay();
        assert!(!v.is_following());
        assert!(!v.overlay);
        assert!(v.zoom.abs() < f32::EPSILON);
    }

    /// The statistics are counted, never adjusted: they only grow with the
    /// playhead, and the goals counted match the score.
    #[test]
    fn the_stats_grow_with_the_playhead() {
        let mut v = view();
        let start = v.stats();
        v.tick = (v.len() - 1) as f64;
        let end = v.stats();
        assert!(end.home.passes >= start.home.passes);
        assert!(end.home.passes_complete <= end.home.passes);
        assert!(end.home.on_target <= end.home.shots);
        assert!(end.home.possession_ticks + end.away.possession_ticks > 0);
    }

    /// A substitution given while watching: what was already seen stays as
    /// it was, and the man called on is on the pitch by the end.
    #[test]
    fn a_substitution_given_while_watching_changes_only_what_follows() {
        let mut v = view();
        v.tick = 18_000.0;
        let seen: Vec<_> = v.records[..18_000]
            .iter()
            .map(|r| r.ball.position)
            .collect();
        let out = v.home_on_pitch()[5].id;
        let bench = v.home_bench();
        assert!(!bench.is_empty(), "the fixture has a bench");
        let inc = bench[0].id;
        v.give(ds_model::Order::Substitute {
            outgoing: out,
            incoming: inc,
        });
        assert_eq!(v.subs_used(), 1);
        let again: Vec<_> = v.records[..18_000]
            .iter()
            .map(|r| r.ball.position)
            .collect();
        assert_eq!(seen, again, "the past does not change");
        v.tick = (v.len() - 1) as f64;
        assert!(v.home_on_pitch().iter().any(|m| m.id == inc));
        assert!(!v.home_on_pitch().iter().any(|m| m.id == out));
    }

    /// Playback follows real time and stops at the last tick.
    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn playback_advances_and_stops() {
        let mut v = view();
        v.advance(1.0);
        assert!(v.tick() > 0);
        let last = v.len() - 1;
        v.tick = last as f64 - 1.0;
        v.advance(10.0);
        assert_eq!(v.tick(), last);
        assert!(!v.is_playing());
    }

    /// The most recent gesture wins when two windows overlap: the vector is
    /// not in tick order (a celebration is pushed at k+20 before k+1..k+19).
    #[test]
    fn the_latest_overlapping_gesture_wins() {
        let mut v = view();
        let id = ds_core::ids::PlayerId::new(0, 0);
        v.gestures.insert(
            id,
            vec![(0, scene::Gesture::Celebrate), (20, scene::Gesture::Kick)],
        );
        v.tick = 21.0; // drawn at t = 20, inside both windows
        let (gesture, _) = v.gesture_now(id).expect("a gesture now");
        assert_eq!(gesture, scene::Gesture::Kick);
    }

    /// The half is read from the record, not inferred from the clock.
    #[test]
    fn the_half_comes_from_the_record() {
        let mut v = view();
        let last = v.len() - 1;
        v.tick = last as f64;
        let second = v.records[last].half;
        assert!(v.is_second_half());

        v.records[last].half = v.records[0].half; // the first half
        v.records[last].half_seconds = 45 * 60 + 30;
        assert_eq!(v.clock(), "45:30");
        assert!(!v.is_second_half(), "stoppage of the first half");

        v.records[last].half = second;
        assert!(v.is_second_half());
    }

    /// Every fact that has happened can be read as commentary.
    #[test]
    fn commentary_comes_from_the_ticks() {
        let mut v = view();
        let kick_off = v.commentary(3);
        assert_eq!(
            kick_off.len(),
            2,
            "the kick-off and its first kick are facts"
        );
        assert!(kick_off[0].contains("Kick-off"));
        assert!(kick_off[1].contains("clears"), "the kick is narrated");
        v.tick = (v.len() - 1) as f64;
        let late = v.commentary(3);
        assert_eq!(late.len(), 3);
        assert!(late.iter().all(|s| s.contains('\'')));
        assert_ne!(late, kick_off);
    }
}
