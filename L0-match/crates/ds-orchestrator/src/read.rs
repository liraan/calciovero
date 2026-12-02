//! The read: how the actor reads the scene he perceives (ADR-039 step 1).
//!
//! **The read is the actor's (ADR-043, 2026-11-10 filters).** The engine
//! provides the observable facts (`PerceivedScene`: who is on the pitch,
//! where, which goal); this module turns them into the options the actor
//! sees, with a salience and a risk (ADR-040). The engine does not
//! prepare the options: it provides the scene.
//!
//! **Plane B by construction (D2).** `PerceivedScene` carries positions
//! and the goal; no latent enters it. The characteristics enter later,
//! in `resolve_choice`, through the custodian.
//!
//! Moved from `ds-match::state` in A.1-bis: the functions are the same,
//! the input is the scene instead of the engine's `SpatialState`.

use ds_core::dmath;
use std::collections::BTreeMap;

use ds_core::geometry::distance_squared;
use ds_core::ids::PlayerId;

use crate::{ChoiceCandidate, ChoiceContext, ChoiceKind, Side};

/// The facts the actor perceives, in Plane B.
///
/// Positions are in cm, the pitch's unit. `BTreeMap`: deterministic
/// iteration (D2). The teams are facts of the match, not latents.
#[derive(Debug, Clone)]
// The dead-ball facts (Laws 8, 13-17) are perceived facts, not configuration.
#[allow(clippy::struct_excessive_bools)]
pub struct PerceivedScene {
    /// The actor who reads the scene.
    pub actor: PlayerId,
    /// The foot the ball is on (ADR-031): `None` in front of him.
    pub ball_foot: Option<Side>,
    /// What moving it onto his better foot costs and gives (ADR-031): the
    /// miss he expects of that foot, and how much nearer the opponents get
    /// while he touches it there, cm. `None`: it is already on it.
    pub shift: Option<(f64, i64)>,
    /// His teammates (the actor excluded).
    pub teammates: Vec<PlayerId>,
    /// The opponents.
    pub opponents: Vec<PlayerId>,
    /// The carrier's own pace with the ball, cm/tick (DD-116): the same
    /// `top_speed_base × with_ball_share` the engine will apply. Zero in a
    /// scene that has no carrier or has not been given this reading.
    pub own_pace_cm_per_tick: f64,
    /// Every player's position, in cm.
    pub positions: BTreeMap<PlayerId, (i32, i32)>,
    /// The goal the actor attacks, in cm.
    pub goal: (i32, i32),
    /// The goal he defends, cm.
    pub own_goal: (i32, i32),
    /// The share of its speed a ball on the grass keeps per tick (the
    /// pitch, which he knows).
    pub ground_keep: f64,
    /// The opponent goalkeeper, if he is in the scene (ADR-047 §3).
    pub keeper: Option<PlayerId>,
    /// The reach of the keeper, in cm (a visible fact: half his height).
    pub keeper_reach_cm: f64,
    /// Whether the actor still has room to carry the ball towards the goal.
    /// When he has none, he plays his best option even if it is not clear:
    /// a player stopped at the edge of the box does not hold the ball
    /// forever (OI-97).
    pub can_carry: bool,
    /// He is taking a penalty: the Laws (Law 14) let him only kick the
    /// ball forward at the goal, every other player behind the mark.
    pub penalty_kick: bool,
    /// He is taking a throw-in: the Laws (Law 15) let him only throw the
    /// ball to a teammate, not kick it or run with it.
    pub throw_in: bool,
    /// The ball is dead for a kick (Laws 8, 13-17): he must play it with his
    /// foot or throw it. He still chooses whom and how; he cannot run with
    /// it, shield it or stop it (DD-104).
    pub dead_ball: bool,
    /// The ball is in the air and he has just won the duel: ADR-064 step 4
    /// gives him the same choice of playing it as on the ground, anywhere in
    /// his own half. The foot's zone and pressure gates of a ground clearance
    /// do not apply.
    pub high_ball: bool,
    /// The teammates he sees attacking the depth, and where each is
    /// running to (the movement, Plane B): the through ball's runners.
    pub runs: BTreeMap<PlayerId, (i32, i32)>,
    /// How far each runner covers in a tick, cm/tick, as the passer believes
    /// (SIM 179): the pace he sees of him, trusted by their intesa and his
    /// game reading. Absent: the generic belief.
    pub run_pace: BTreeMap<PlayerId, f64>,
    /// How far ahead he imagines, cm (his anticipation, ADR-052 e): an
    /// option that ends farther he cannot see through.
    pub horizon_cm: f64,
    /// The miss he expects of his strike from how he is moving and how
    /// tired he is, radians, as well as he reads it (plan L0-CLOSE 11).
    pub strike_error_rad: f64,
    /// How much pressure disturbs his kick, as he knows his own composure
    /// (DD-47, ADR-057): the factor the engine applies when he strikes.
    /// 1.0: an average composure, as before.
    pub own_nerves: f64,
    /// The players he sees, where they will be by his next decision, going
    /// as they are going (plan L0-CLOSE 11, holding the ball up): a
    /// teammate running up, an opponent getting back. Empty: he does not
    /// weigh holding it.
    pub soon: BTreeMap<PlayerId, (i32, i32)>,
    /// How sure he is to keep the ball shielding it against a man on him,
    /// as he knows his body (`DuelBalance::answer_confidence`, shield).
    pub shield_keep: f64,
    /// How far he trusts what he imagines the others will do, his game
    /// reading (ADR-052: he misjudges them as poorly as he reads the game):
    /// what he sees now is sure, what he foresees is worth this much of it.
    pub foresight: f64,
    /// How the players he sees are moving, cm/tick (plan L0-CLOSE 11): a
    /// pass is played where the man will be, not where he is.
    pub motion: BTreeMap<PlayerId, (i16, i16)>,
    /// Two men nearer than this share of their distance from him, across
    /// his line of sight, look level to him (ADR-062 (b): the eye's
    /// threshold, about 8 mrad, Wühr et al. 2015). Zero: he sees exactly.
    pub level_share: f64,
    /// What he reckons of a teammate's reception (ADR-058): the same
    /// difficulty the engine judges, as well as he reads the game.
    pub reception: ReceptionReckoning,
}

/// Minimum distance from the nearest opponent for a pass receiver, cm.
pub const PASS_FREEDOM_CM: i64 = 300;

/// ADR-040: room at the end of a pass is salience, not a yes/no gate. The
/// declared threshold grades it; no new number and no option is taken away.
fn freedom_share(freedom: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)] // cm on a pitch
    let (f, threshold) = (freedom as f64, PASS_FREEDOM_CM as f64);
    f / (f + threshold)
}

/// What a passer reckons of the reception he plays to.
///
/// ADR-058, ADR-052: what he foresees is what happens. The default
/// reckons every touch clean (a reading of zero), as before the reception
/// had a difficulty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReceptionReckoning {
    /// His reading of the game: a poor reader underrates how hard a ball
    /// is to control (as the shooter his own miss, `SIM_VERSION` 90).
    pub reading: f64,
    /// His teammates' first touch, which he knows from playing with them.
    pub first_touch: BTreeMap<PlayerId, f64>,
    /// The hardest ball a kick produces, cm/tick (`kick.json`).
    pub speed_ref: f64,
    /// The farthest an opponent contests the ball, cm (`duel.json`).
    pub reach_cm: f64,
    /// The share of its speed a ball in the air keeps per tick (the air,
    /// which he knows as he knows the grass, `ball.json`).
    pub air_keep: f64,
    /// The height of every man in his scene, cm: he sees it.
    pub heights: BTreeMap<PlayerId, f64>,
    /// What he believes each man is worth in the air (`duel.json`'s aerial
    /// force, ADR-042): a teammate's, which he knows from playing with
    /// him; an opponent's from his size only, the rest as an average man
    /// (OI-102, SIM 149).
    pub aerial: BTreeMap<PlayerId, f64>,
    /// How well he knows each teammate (the match's intesa, `[0, 1]`):
    /// with his game reading, how far he trusts what he knows of a mate's
    /// touch and of his worth in the air (SIM 190, the same trust as the
    /// runner's pace of SIM 179). Absent: a stranger, an average man.
    pub intesa: BTreeMap<PlayerId, f64>,
    /// The base of his own pass's miss as he reckons it, radians (SIM 194,
    /// as the shooter's own miss): his passing and the foot the ball is on,
    /// as well as he reads the game; `0` when he has not reckoned it.
    pub pass_miss_rad: f64,
    /// What the passer believes of each mate's pass's miss, radians: the
    /// same trust that grades his touch and his reach of them (SIM 190).
    /// The receiver of a pass he imagines is another man, whose next kick
    /// is read with this belief, not with the passer's own foot.
    pub pass_miss_by_mate: BTreeMap<PlayerId, f64>,
    /// How much pressure disturbs each mate's kick as the passer believes
    /// (DD-47): the imagined receiver is another man, whose pass spreads
    /// under pressure by *his* composure, not by the passer's.
    pub pass_nerves_by_mate: BTreeMap<PlayerId, f64>,
    /// The control radius a reach is read from, cm (`reception.json`).
    pub control_radius_cm: f64,
    /// How far from his feet he believes each teammate reaches a ball
    /// passing him, cm (SIM 194): the control radius by the reactivity he
    /// believes of him (the reach of `offball.json`).
    pub ball_reach: BTreeMap<PlayerId, f64>,
}

/// A ground pass weighed to arrive rolling (`kick.json`), struck at `v0`
/// over `d` cm: controlled where it reaches `receiver` (`controls`)?
fn controls_ground(
    scene: &PerceivedScene,
    players: &[ds_calculator::thought::Imagined],
    receiver: PlayerId,
    (at, d, v0): ((i32, i32), f64, f64),
) -> bool {
    let k = mind().kick;
    let arrive = k.pass_arrive_cm_per_tick.min(v0);
    let ticks = k.rolling_ticks(d, v0, scene.ground_keep);
    controls(scene, players, receiver, (at, arrive, ticks))
}

/// Whether a teammate at `at` is in an offside position as the passer at
/// `from` sees it (Law 11, as the engine's `rules::offside_position`
/// applies it): in the opponents' half, nearer their goal line than both
/// the ball and the second-last opponent he sees. A pass to him is a free
/// kick for them: lost where he stands (`SIM_VERSION` 107; before, nearly
/// every offside flagged was the receiver the passer chose).
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // cm on a pitch
fn offside_to(scene: &PerceivedScene, from: (i32, i32), at: (i32, i32)) -> bool {
    let depth = |x: i32| (scene.goal.0 - x).abs();
    let mut opp: Vec<(i32, (i32, i32))> = scene
        .opponents
        .iter()
        .filter_map(|o| scene.positions.get(o))
        .map(|p| (depth(p.0), *p))
        .collect();
    opp.sort_unstable();
    let Some(&(second_last, line_man)) = opp.get(1) else {
        return false;
    };
    let half = (scene.goal.0 - scene.own_goal.0).abs() / 2;
    if depth(at.0) >= half || depth(at.0) >= depth(from.0) {
        return false;
    }
    // He sees the line as his eye projects it (ADR-062; Oudejans et al.
    // 2000, Nature 404, 33): two men are "in line" when they stand on the
    // same line of sight from him, so the line he reads runs through the
    // second-last defender along his sight, not parallel to the goal line.
    // Level with that defender he reads it right; off it, he misreads it,
    // the more the wider apart the two men are. Looking along the depth
    // (the line of sight nearer the length of the pitch than its width)
    // the projection tells him nothing and he reads the true line: the
    // depth he misjudges then is the open part of ADR-062 §5.
    let (sx, sy) = (line_man.0 - from.0, line_man.1 - from.1);
    let line = if sy.abs() <= sx.abs() {
        second_last
    } else {
        let along = f64::from(at.1 - from.1) / f64::from(sy);
        depth(f64::from(sx).mul_add(along, f64::from(from.0)).round() as i32)
    };
    // Nearer to the line than his eye can tell apart at that distance, the
    // runner looks level with it, and level is onside (ADR-062 (b); Wühr,
    // Fasold and Memmert 2015: about 8 mrad).
    let far = dmath::hypot(f64::from(at.0 - from.0), f64::from(at.1 - from.1));
    let ahead = f64::from(line - depth(at.0));
    ahead > far * scene.level_share
}

/// A lofted pass over `d` cm, `flight` ticks in the air: controlled where
/// it comes down, at the speed the air left it (`controls`)?
fn controls_lofted(
    scene: &PerceivedScene,
    players: &[ds_calculator::thought::Imagined],
    receiver: PlayerId,
    (at, d, flight): ((i32, i32), f64, f64),
) -> bool {
    // The speed he gives it so that it lands there through the air (the
    // engine's own weighing, `resolve_pass`), and what the air leaves it.
    controls(
        scene,
        players,
        receiver,
        (at, lob_landing(scene, d, flight), flight),
    )
}

/// The speed a lofted pass over `d` cm still has where it comes down after
/// `flight` ticks: struck so that the air carries it there (the engine's
/// own weighing, `resolve_pass`), less what the air took (code audit D:
/// written twice).
fn lob_landing(scene: &PerceivedScene, d: f64, flight: f64) -> f64 {
    let a = scene.reception.air_keep.clamp(0.0, 0.999_999);
    let carried = ((1.0 - dmath::powf(a, flight)) / (1.0 - a)).max(1.0);
    d / carried * dmath::powf(a, flight)
}

/// When he believes the man `id`, standing at `at`, reaches `point`: as he
/// sees him moving, the engine's average man (DD-137, SIM 261).
fn seen_arrival(scene: &PerceivedScene, id: PlayerId, at: (i32, i32), point: (i32, i32)) -> f64 {
    let t = &mind().thought;
    let vel = scene
        .motion
        .get(&id)
        .map_or((0.0, 0.0), |m| (f64::from(m.0), f64::from(m.1)));
    ds_calculator::thought::Imagined {
        at,
        vel,
        speed: t.believed_speed_cm_per_tick,
        accel: t.believed_accel_cm_per_tick2,
        reach: scene.reception.reach_cm,
        reaction: t.believed_reaction_ticks,
        mate: false,
    }
    .arrival(point)
}

/// Where a lofted pass from `from` to `to` is lost if nobody takes it where
/// it comes down: it runs on along its line as fast as the air left it (no
/// bounce, the ball's declared physics), into his own goal if it goes there
/// before it stops (`runs_into_goal`, as for a ground pass; `SIM_VERSION`
/// 110: a lofted back pass to the keeper that he missed ran into the net),
/// else where it came down.
#[allow(clippy::cast_precision_loss)] // cm on a pitch
fn lofted_missed_at(
    scene: &PerceivedScene,
    from: (i32, i32),
    to: (i32, i32),
    flight: f64,
) -> (i32, i32) {
    let d = (distance_squared(from, to) as f64).sqrt();
    let landing = lob_landing(scene, d, flight);
    let run_on = landing / (1.0 - scene.ground_keep).max(0.001);
    if runs_into_goal(from, to, scene.own_goal, run_on) {
        scene.own_goal
    } else {
        goes_out_at(scene, from, to, run_on).unwrap_or(to)
    }
}

/// Where the opponents' ball is, if a ball from `from` that nobody takes
/// at `to` runs on `run_on` cm along its line and leaves the pitch before
/// it stops (DD-132, SIM 258): the restart the Laws give them, read where
/// it is played. Over a touchline, their throw-in where it went out (Law
/// 15); over the goal line he attacks, their goal kick from their goal area
/// (Law 16); over his own goal line beside the posts, their corner, whose
/// danger is the cross into his area, read at the penalty area line as for
/// the clearance behind his goal (Law 17, DD-10). `None` if it stops on
/// the pitch. Before, a missed long ball was always the opponents' ball
/// where it came down, though in a real match many go out, and the
/// restart costs less than the ball lost in play (SIM 213's objection to
/// the loft's lookahead).
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // cm on a pitch
fn goes_out_at(
    scene: &PerceivedScene,
    from: (i32, i32),
    to: (i32, i32),
    run_on: f64,
) -> Option<(i32, i32)> {
    let law = ds_calculator::laws::law1();
    let length = f64::from((scene.goal.0 - scene.own_goal.0).abs());
    let width = f64::from(scene.own_goal.1 * 2);
    let (dx, dy) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
    let norm = dmath::hypot(dx, dy);
    if norm < 1.0 {
        return None;
    }
    let (ux, uy) = (dx / norm, dy / norm);
    let (x0, y0) = (f64::from(to.0), f64::from(to.1));
    // The first line its run crosses, as a share of the run.
    let cross = |p0: f64, u: f64, edge: f64| {
        if u.abs() < 1e-9 {
            f64::INFINITY
        } else {
            let s = (edge - p0) / u;
            if s >= 0.0 { s } else { f64::INFINITY }
        }
    };
    let sx = cross(x0, ux, if ux > 0.0 { length } else { 0.0 });
    let sy = cross(y0, uy, if uy > 0.0 { width } else { 0.0 });
    let s = sx.min(sy);
    if s > run_on {
        return None;
    }
    let forward = if scene.goal.0 >= scene.own_goal.0 {
        1
    } else {
        -1
    };
    if sy <= sx {
        let x = ux.mul_add(s, x0).round() as i32;
        let y = if uy > 0.0 { scene.own_goal.1 * 2 } else { 0 };
        return Some((x, y));
    }
    let x_out = (if ux > 0.0 { length } else { 0.0 }) as i32;
    if x_out == scene.goal.0 {
        Some((
            scene.goal.0 - forward * law.goal_area_depth_cm,
            scene.goal.1,
        ))
    } else {
        Some((
            scene.own_goal.0 + forward * law.penalty_area_depth_cm,
            scene.own_goal.1,
        ))
    }
}

/// Whether he imagines `receiver` controlling a ball that reaches `at` at
/// `speed` cm/tick after `ticks`, with the opponents he imagines running
/// to it meanwhile (ADR-058: the engine's own difficulty, against the
/// receiver's first touch; a poor reader underrates it).
#[allow(clippy::cast_precision_loss)] // cm on a pitch
fn controls(
    scene: &PerceivedScene,
    players: &[ds_calculator::thought::Imagined],
    receiver: PlayerId,
    (at, speed, ticks): ((i32, i32), f64, f64),
) -> bool {
    let r = &scene.reception;
    let Some(first_touch) = r.first_touch.get(&receiver).copied() else {
        return true;
    };
    let opponent = players
        .iter()
        .filter(|p| !p.mate)
        .map(|p| {
            let run = p.covered_towards(at, ticks);
            ((distance_squared(p.at, at) as f64).sqrt() - run).max(0.0)
        })
        .fold(f64::INFINITY, f64::min);
    let difficulty =
        ds_calculator::control::reception_difficulty(speed, r.speed_ref, opponent, r.reach_cm);
    first_touch >= r.reading * difficulty
}

/// Regulatory goal width, cm (7.32 m, Law 1): from `laws.json` (code
/// audit C1: it was written here by hand).
fn goal_width_cm() -> i64 {
    2 * i64::from(ds_calculator::laws::law1().goal_half_width_cm)
}
/// The ball's radius, cm (Law 2: a circumference of 68-70 cm).
pub use ds_core::geometry::BALL_RADIUS_CM;

/// Pass distance below this: the pass is not plausible, cm.
const PASS_MIN_CM: i64 = 500;
/// Pass distance: from here the plateau of the plausible short pass, cm.
const PASS_NEAR_CM: i64 = 1000;
/// Pass distance: from here the ramp down of the plausible long pass, cm.
const PASS_FAR_CM: i64 = 3000;
/// Pass distance above this: the pass is not plausible, cm.
const PASS_MAX_CM: i64 = 4500;

/// Duel proximity range, cm: an opponent nearer than this to a pass's
/// line closes the lane (`line_quality`, the off-ball lane read).
const DUEL_PROXIMITY_CM: i64 = 500;

/// The plausible-distance hump: 0 outside `[PASS_MIN_CM, PASS_MAX_CM]`,
/// 1 on the plateau, 0 again above `PASS_MAX_CM`.
///
/// Piecewise linear, deterministic, no trig (L0.11 §4.10). The numbers
/// are declared arbitrary; the family (a hump) is ADR-040 design
/// choice (dated note 2026-11-09).
#[must_use]
#[allow(clippy::cast_precision_loss)] // distances in cm: well inside f64's exact range (2^52)
pub fn distance_plausible(d_cm: i64) -> f64 {
    if d_cm <= PASS_MIN_CM || d_cm >= PASS_MAX_CM {
        return 0.0;
    }
    if d_cm < PASS_NEAR_CM {
        return ((d_cm - PASS_MIN_CM) as f64) / ((PASS_NEAR_CM - PASS_MIN_CM) as f64);
    }
    if d_cm <= PASS_FAR_CM {
        return 1.0;
    }
    ((PASS_MAX_CM - d_cm) as f64) / ((PASS_MAX_CM - PASS_FAR_CM) as f64)
}

/// `1 - (blocked / samples)`: how clear the passing lane is.
///
/// Three samples at 25/50/75% of the segment. A sample is "blocked" when
/// some opponent is within `DUEL_PROXIMITY_CM` of it. Declared triangular
/// approximation: a real interceptor is a cone not checked, only the
/// distance. The simplification is stated in ADR-040 dated note.
#[must_use]
#[allow(clippy::cast_precision_loss)]
#[allow(clippy::cast_possible_truncation)] // sample coords: from + (dx * k) / 4, well inside i32
pub fn line_quality(from: (i32, i32), to: (i32, i32), opponents: &[(i32, i32)]) -> f64 {
    if opponents.is_empty() {
        return 1.0;
    }
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let mut blocked = 0_u32;
    let samples = 3_u32;
    for k in 1..=samples {
        // k / (samples + 1) for k = 1..=samples -> 25/50/75 of the segment
        let num = i64::from(k);
        let den = i64::from(samples + 1);
        let sx = from.0 + ((i64::from(dx) * num) / den) as i32;
        let sy = from.1 + ((i64::from(dy) * num) / den) as i32;
        let hit = opponents.iter().any(|&op| {
            let dx = i64::from(sx) - i64::from(op.0);
            let dy = i64::from(sy) - i64::from(op.1);
            (dx * dx + dy * dy).isqrt() < DUEL_PROXIMITY_CM
        });
        if hit {
            blocked += 1;
        }
    }
    1.0 - (f64::from(blocked) / f64::from(samples))
}

/// The visible angular width of the goal mouth from `pos`, in `[0, 1]`.
///
/// `sin(angle)` = `|cross(a, b)| / (|a| * |b|)` with `a = post1 - pos`,
/// `b = post2 - pos`. Polynomial, deterministic, no trig (L0.11 §4.10).
#[must_use]
#[allow(clippy::cast_precision_loss)]
#[allow(clippy::cast_possible_truncation)] // sample coords: from + (dx * k) / 4, well inside i32
pub fn goal_cone(pos: (i32, i32), goal: (i32, i32)) -> f64 {
    let half = goal_width_cm() / 2;
    let a = (
        i64::from(goal.0) - i64::from(pos.0),
        i64::from(goal.1 - half as i32) - i64::from(pos.1),
    );
    let b = (
        i64::from(goal.0) - i64::from(pos.0),
        i64::from(goal.1 + half as i32) - i64::from(pos.1),
    );
    let cross = (a.0 * b.1 - a.1 * b.0).abs();
    let len_a = (a.0 * a.0 + a.1 * a.1).isqrt();
    let len_b = (b.0 * b.0 + b.1 * b.1).isqrt();
    let denom = (len_a * len_b) as f64;
    if denom <= 0.0 {
        return 0.0;
    }
    (cross as f64 / denom).clamp(0.0, 1.0)
}
/// Distance (cm) from `p` to the segment `a`--`b`, as an `f64`.
///
/// Integer geometry on `i64`, one float only at the end. Used by the
/// keeper read (ADR-047 §3): a shot from the covered side is hard to
/// notice.
#[must_use]
#[allow(clippy::cast_precision_loss)] // cm: well inside f64 exact range
pub fn point_to_segment_distance_cm(a: (i32, i32), b: (i32, i32), p: (i32, i32)) -> f64 {
    let abx = i64::from(b.0 - a.0);
    let aby = i64::from(b.1 - a.1);
    let apx = i64::from(p.0 - a.0);
    let apy = i64::from(p.1 - a.1);
    let ab2 = abx * abx + aby * aby;
    let (cx, cy) = if ab2 == 0 {
        (i64::from(a.0), i64::from(a.1))
    } else {
        let t_num = (apx * abx + apy * aby).clamp(0, ab2);
        (
            i64::from(a.0) + (t_num * abx) / ab2,
            i64::from(a.1) + (t_num * aby) / ab2,
        )
    };
    let dx = i64::from(p.0) - cx;
    let dy = i64::from(p.1) - cy;
    ((dx * dx + dy * dy) as f64).sqrt()
}

/// The pressure on the carrier (ADR-050): 1 with an opponent at his feet,
/// 0 beyond `choice_pressure_radius_cm`.
#[allow(clippy::cast_precision_loss)] // pitch distances are far below 2^52
fn pressure_on(
    pos: (i32, i32),
    scene: &PerceivedScene,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> f64 {
    scene
        .opponents
        .iter()
        .filter_map(|o| scene.positions.get(o).copied())
        .map(|opos| distance_squared(pos, opos).isqrt())
        .min()
        .map_or(0.0, |d| {
            let r = balance.choice_pressure_radius_cm.max(1);
            (1.0 - (d as f64) / (r as f64)).clamp(0.0, 1.0)
        })
}

/// How much the nearest outfield opponent hurries his kick, in `[0, 1]`:
/// the same the engine applies to the kick (`kick_pressure_radius_cm`).
#[allow(clippy::cast_precision_loss)] // cm: well inside f64 exact range
fn kick_pressure(
    pos: (i32, i32),
    scene: &PerceivedScene,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
    closing_cm: i64,
) -> f64 {
    scene
        .opponents
        .iter()
        .filter(|o| Some(**o) != scene.keeper)
        .filter_map(|o| scene.positions.get(o).copied())
        .map(|opos| (distance_squared(pos, opos).isqrt() - closing_cm).max(0))
        .min()
        .map_or(0.0, |d| {
            let r = balance.kick_pressure_radius_cm.max(1);
            (1.0 - (d as f64) / (r as f64)).clamp(0.0, 1.0)
        })
}

/// The pressure a pass's miss reckons with: the pressure on the kick, except
/// for a throw, which leaves the hands without that pressure (Law 15), as
/// `resolve_pass` applies it.
fn pass_error_pressure(
    pos: (i32, i32),
    scene: &PerceivedScene,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> f64 {
    if scene.throw_in {
        0.0
    } else {
        kick_pressure(pos, scene, balance, 0)
    }
}

/// The directions he may carry the ball in, as unit vectors (thousandths):
/// towards the goal, and turned 35 and 70 degrees to either side, so that
/// he may take it into the space beside a man (fixed rotations, no trig in
/// the simulation path).
fn carry_directions(pos: (i32, i32), goal: (i32, i32)) -> Vec<(f64, f64)> {
    let (gx, gy) = (f64::from(goal.0 - pos.0), f64::from(goal.1 - pos.1));
    let len = dmath::hypot(gx, gy).max(1.0);
    let (ux, uy) = (gx / len, gy / len);
    let rot = |c: f64, s: f64| (ux.mul_add(c, -(uy * s)), ux.mul_add(s, uy * c));
    vec![
        (ux, uy),
        rot(0.8192, 0.5736),
        rot(0.8192, -0.5736),
        rot(0.3420, 0.9397),
        rot(0.3420, -0.9397),
    ]
}

/// What carrying the ball in direction `dir` is worth (ADR-052), and where
/// it takes him: as far as the room the opponents ahead leave, at most
/// `carry_room_ref_cm`, against who could get there first; within the
/// pitch.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // cm on a pitch
fn carry_salience(
    pos: (i32, i32),
    (goal, own_goal): ((i32, i32), (i32, i32)),
    dir: (f64, f64),
    opponents: &[(i32, i32)],
    risk_appetite: f64,
    own_pace_cm_per_tick: f64,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> (f64, (i32, i32)) {
    let reference = balance.carry_room_ref_cm.max(1) as f64;
    // The room: the nearest opponent in front of him in that direction
    // (within 45 degrees of it).
    let room = opponents
        .iter()
        .filter_map(|o| {
            let (ox, oy) = (f64::from(o.0 - pos.0), f64::from(o.1 - pos.1));
            let d = dmath::hypot(ox, oy);
            let along = ox.mul_add(dir.0, oy * dir.1);
            (along > std::f64::consts::FRAC_1_SQRT_2 * d).then_some(d)
        })
        .fold(reference, f64::min);
    let goal_dist = dmath::hypot(f64::from(goal.0 - pos.0), f64::from(goal.1 - pos.1));
    let step = room.min(goal_dist);
    let (length, width) = ((goal.0 - own_goal.0).abs(), goal.1 * 2);
    let ahead = (
        dir.0.mul_add(step, f64::from(pos.0)).round() as i32,
        dir.1.mul_add(step, f64::from(pos.1)).round() as i32,
    );
    let ahead = (
        ahead.0.clamp(0, length),
        ahead.1.clamp(100, (width - 100).max(100)),
    );
    let m = mind();
    // DD-116: his own legs, not the pace he believes of the opponents.
    // Zero is the fallback of a scene without this reading (tests, probes).
    let own_pace = if own_pace_cm_per_tick > 0.0 {
        own_pace_cm_per_tick
    } else {
        m.thought.believed_speed_cm_per_tick
    };
    // DD-137: he too runs as the engine runs a man, accelerating up to his
    // own pace with the ball, as the opponents are believed to; a constant
    // pace for him against accelerating opponents would favour every carry.
    let mine = ds_calculator::thought::run_ticks(
        step,
        0.0,
        own_pace,
        m.thought.believed_accel_cm_per_tick2,
    );
    let theirs = opponents
        .iter()
        .map(|o| {
            let run = dmath::hypot(f64::from(o.0 - ahead.0), f64::from(o.1 - ahead.1));
            m.thought.arrival_ticks(run, 0.0)
        })
        .fold(f64::INFINITY, f64::min);
    let confidence = m.thought.confidence(theirs - mine);
    let gain = space_value(ahead, goal, own_goal);
    let loss = space_value(pos, own_goal, goal);
    (
        ds_calculator::thought::ThoughtBalance::expected(confidence, gain, loss, risk_appetite),
        ahead,
    )
}

/// The balances the player's thought reads (ADR-052), parsed once.
pub(crate) struct Mind {
    pub(crate) thought: ds_calculator::thought::ThoughtBalance,
    pub(crate) kick: ds_calculator::kick::KickBalance,
    pub(crate) save: ds_calculator::save::SaveBalance,
}

pub(crate) fn mind() -> &'static Mind {
    static MIND: std::sync::OnceLock<Mind> = std::sync::OnceLock::new();
    MIND.get_or_init(|| {
        let save = ds_calculator::save::SaveBalance::load();
        let duel = ds_calculator::duel::DuelBalance::load();
        let mut thought = ds_calculator::thought::ThoughtBalance::load();
        // The keeper's reach he imagines, from the same values the engine
        // uses: the reference keeper's height, his arms, an average jump.
        thought.believed_keeper_reach_cm = 0.5f64.mul_add(
            f64::from(duel.jump_ref_cm),
            save.reference_keeper_height_cm + f64::from(duel.hands_reach_cm),
        );
        Mind {
            thought,
            kick: ds_calculator::kick::KickBalance::load(),
            save,
        }
    })
}

/// The players as the actor imagines them (ADR-052 §2): those he
/// perceives, at the speed and reaction he believes they have.
fn imagined(scene: &PerceivedScene) -> Vec<ds_calculator::thought::Imagined> {
    let t = &mind().thought;
    let mut v = Vec::new();
    for (ids, mate) in [(&scene.teammates, true), (&scene.opponents, false)] {
        for id in ids {
            if *id == scene.actor {
                continue;
            }
            if let Some(at) = scene.positions.get(id).copied() {
                // DD-137: as he sees him moving, the engine's average man.
                let vel = scene
                    .motion
                    .get(id)
                    .map_or((0.0, 0.0), |m| (f64::from(m.0), f64::from(m.1)));
                // How far he meets a ball: what the passer believes of an
                // opponent (`duel.json`), of a mate what he knows of him.
                let reach = if mate {
                    scene
                        .reception
                        .ball_reach
                        .get(id)
                        .copied()
                        .unwrap_or(scene.reception.reach_cm)
                } else {
                    scene.reception.reach_cm
                };
                v.push(ds_calculator::thought::Imagined {
                    at,
                    vel,
                    speed: t.believed_speed_cm_per_tick,
                    accel: t.believed_accel_cm_per_tick2,
                    reach,
                    reaction: t.believed_reaction_ticks,
                    mate,
                });
            }
        }
    }
    v
}

/// Where he expects the keeper to stand off his line when the ball is
/// `d` cm from the goal, for a space he imagines and cannot see yet: where
/// keepers stand when a shot is struck, from a source (DD-130, SIM 256).
/// Before, 2 m up to 6 m as the ball came near: inside 8 m the keeper he
/// imagined stood on the shooter, and the space nearest the goal was worth
/// no chance at all.
pub(crate) fn keeper_off(d: f64) -> f64 {
    mind().thought.keeper_off(d)
}

// The two shared measures live in `behaviour` (one definition, no copy);
// the old paths stay valid for the engine's callers.
pub use crate::behaviour::{soon, space_value};

/// The opponents' lines, as a player reads them (ADR-052).
///
/// Their first line of pressure, their midfield line and their last line,
/// by depth along his own direction of attack (`forward`). Men within
/// `same_line_cm` of each other in depth are one line; when they form more
/// than three, the two nearest become one until three remain. The caller
/// leaves their keeper out: he is not a line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lines {
    /// The first line of pressure, nearest his own goal, cm.
    pub first: Option<i32>,
    /// The midfield line, cm.
    pub middle: Option<i32>,
    /// The last line, nearest their goal, cm.
    pub last: Option<i32>,
}

/// Reads the lines of `opponents` (`x` coordinates, cm) towards `goal`.
#[must_use]
pub fn lines(opponents: &[(i32, i32)], forward: i32) -> Lines {
    let mut xs: Vec<i32> = opponents.iter().map(|p| p.0 * forward).collect();
    xs.sort_unstable();
    let same = mind().thought.same_line_cm;
    let mut groups: Vec<(i64, i64)> = Vec::new();
    let mut prev = 0;
    for (i, x) in xs.into_iter().enumerate() {
        if i == 0 || x - prev > same {
            groups.push((i64::from(x), 1));
        } else if let Some(g) = groups.last_mut() {
            g.0 += i64::from(x);
            g.1 += 1;
        }
        prev = x;
    }
    // A side spread over four lines still reads as three: the two nearest
    // lines are one, the gaps between the repartitions stay.
    while groups.len() > 3 {
        let mut nearest = 0;
        let mut gap = i64::MAX;
        for i in 0..groups.len() - 1 {
            let g = groups[i + 1].0 / groups[i + 1].1 - groups[i].0 / groups[i].1;
            if g < gap {
                gap = g;
                nearest = i;
            }
        }
        let (sum, n) = groups.remove(nearest + 1);
        groups[nearest].0 += sum;
        groups[nearest].1 += n;
    }
    let at = |g: &(i64, i64)| {
        i32::try_from(g.0 / g.1)
            .unwrap_or(0)
            .saturating_mul(forward)
    };
    match groups.len() {
        0 => Lines::default(),
        1 => Lines {
            first: Some(at(&groups[0])),
            middle: None,
            last: Some(at(&groups[0])),
        },
        2 => Lines {
            first: Some(at(&groups[0])),
            middle: None,
            last: Some(at(&groups[1])),
        },
        _ => Lines {
            first: Some(at(&groups[0])),
            middle: Some(at(&groups[1])),
            last: Some(at(&groups[2])),
        },
    }
}

/// How many of their lines a ball leaves behind (ADR-052 §3), from 0 to 3.
///
/// A line passed is a line the opponents must recover. Only depth towards
/// their goal counts: a pass along a line, or back past one, breaks nothing
/// for the side with the ball.
#[must_use]
pub fn lines_broken(from: (i32, i32), to: (i32, i32), lines: &Lines, forward: i32) -> u32 {
    let (a, b) = (from.0 * forward, to.0 * forward);
    if b <= a {
        return 0;
    }
    let (lo, hi) = (a, b);
    let mut broken = 0;
    let mut prev = None;
    for at in [lines.first, lines.middle, lines.last]
        .into_iter()
        .flatten()
    {
        let depth = at * forward;
        // One line read as both first and last counts once.
        if depth > lo && depth < hi && Some(depth) != prev {
            broken += 1;
            prev = Some(depth);
        }
    }
    broken
}

/// The worth of a pass as a factor of the space it reaches: every opposing
/// line it plays past is worth `line_break_milli` more (`thought.json`).
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn line_break(from: (i32, i32), to: (i32, i32), lines: &Lines, forward: i32) -> f64 {
    1.0 + f64::from(lines_broken(from, to, lines, forward))
        * f64::from(mind().thought.line_break_milli)
        / 1000.0
}

/// The lines of the opponents in `scene`, and his direction of attack.
fn scene_lines(scene: &PerceivedScene) -> (Lines, i32) {
    let forward = if scene.goal.0 >= scene.own_goal.0 {
        1
    } else {
        -1
    };
    let them: Vec<_> = scene
        .opponents
        .iter()
        .filter(|id| Some(**id) != scene.keeper)
        .filter_map(|id| scene.positions.get(id).copied())
        .collect();
    (lines(&them, forward), forward)
}

/// The worth of an option (ADR-052 §3): by the forecast's confidence it
/// reaches `gain_at` for his side; otherwise the opponents have `loss_at`.
fn worth(
    scene: &PerceivedScene,
    from: (i32, i32),
    confidence: f64,
    gain_at: (i32, i32),
    loss_at: (i32, i32),
    appetite: f64,
    lines: &(Lines, i32),
) -> f64 {
    // ADR-052 §3: besides the chance quality of the space it reaches, a
    // pass is worth what it breaks on the way — every opposing line left
    // behind is one the opponents must recover. The lines belong to the
    // scene, so they are read once by the caller, not once per candidate.
    let gain = space_value(gain_at, scene.goal, scene.own_goal)
        * line_break(from, gain_at, &lines.0, lines.1);
    worth_of(scene, confidence, gain_at, gain, loss_at, appetite)
}

/// The same weighing with the gain already known (OI-116, ADR-101): a pass
/// may be worth the best option the receiver has where it arrives, not only
/// the space of that point.
fn worth_of(
    scene: &PerceivedScene,
    confidence: f64,
    gain_at: (i32, i32),
    gain: f64,
    loss_at: (i32, i32),
    appetite: f64,
) -> f64 {
    let loss = space_value(loss_at, scene.own_goal, scene.goal);
    let confidence = foresee(scene, confidence, gain_at);
    ds_calculator::thought::ThoughtBalance::expected(confidence, gain, loss, appetite)
}

/// His confidence in an option that ends at `at`, through his horizon
/// (ADR-052 e, anticipation): within it as he forecast it; beyond it he
/// cannot see how it ends, and it falls towards a coin he does not toss
/// (half), the more the farther.
#[allow(clippy::cast_precision_loss)] // cm on a pitch
fn foresee(scene: &PerceivedScene, confidence: f64, at: (i32, i32)) -> f64 {
    let Some(me) = scene.positions.get(&scene.actor).copied() else {
        return confidence;
    };
    let d = distance_squared(me, at).isqrt() as f64;
    // A nothing he knows now stays nothing (SIM 203, T25): the mate offside
    // as the ball is played (Law 11), the ball that would end in his own
    // net, a touch no one could make. The horizon blurs how a play goes on,
    // not a fact of this moment. Before, beyond it a zero rose towards a
    // half, and long balls to men offside were worth playing.
    if d <= scene.horizon_cm || confidence <= 0.0 {
        return confidence;
    }
    let seen = (scene.horizon_cm / d.max(1.0)).clamp(0.0, 1.0);
    (confidence - 0.5).mul_add(seen, 0.5)
}

/// How sure he is that his side gets the ball first along a forecast.
fn sure(players: &[ds_calculator::thought::Imagined], f: &ds_calculator::thought::Forecast) -> f64 {
    let t = &mind().thought;
    match f.first {
        Some(i) if players[i].mate => t.confidence(f.margin),
        Some(_) => t.confidence(-f.margin),
        None => t.confidence(0.0) * 0.8,
    }
}

/// How clear the shot line is for this power. SIM 234 reads the power of
/// the strike; SIM 237 grades who wins the race instead of turning the
/// shot into zero as soon as any opponent can reach the line. A mate
/// arriving first opens the line, an opponent closes it, by the same
/// margin the passer's own forecast uses everywhere else (ADR-052).
/// DD-109: when no mate reaches the line the other side of that race is
/// empty and the margin is infinite; the ball itself is then the racer,
/// read by the same arrival comparison the forecast makes.
fn shot_clear(
    pos: (i32, i32),
    goal: (i32, i32),
    contenders: &[ds_calculator::thought::Imagined],
    power: f64,
) -> f64 {
    let m = mind();
    let speed = m.kick.speed(power, 0.5);
    let forecast = ds_calculator::thought::who_first(
        pos,
        goal,
        (speed, 1.0),
        contenders,
        m.thought.forecast_step_cm,
    );
    match forecast.first {
        None => 1.0,
        Some(i) if contenders[i].mate => m.thought.confidence(forecast.margin),
        Some(_) if forecast.margin.is_finite() => m.thought.confidence(-forecast.margin),
        Some(i) => {
            // No mate on the line: measure the man against the ball at his
            // own point on it, the same reaction + run / pace the forecast
            // compares with the ball's time there. Standing on the line
            // costs him nothing; a man who has to run across it loses time.
            let p = &contenders[i];
            let dx = f64::from(goal.0 - pos.0);
            let dy = f64::from(goal.1 - pos.1);
            let along = f64::mul_add(
                f64::from(p.at.1 - pos.1),
                dy,
                f64::from(p.at.0 - pos.0) * dx,
            );
            let at = (along / f64::mul_add(dy, dy, dx * dx).max(1.0)).clamp(0.0, 1.0);
            #[allow(clippy::cast_possible_truncation)] // cm on a pitch
            let meet = (
                pos.0 + (at * dx).round() as i32,
                pos.1 + (at * dy).round() as i32,
            );
            let ball = at * dmath::hypot(dx, dy) / speed;
            m.thought.confidence(p.arrival(meet) - ball)
        }
    }
}

/// The shot candidates (ADR-046 §1, ADR-047, ADR-050, ADR-051): within
/// range, one complete phrase per power, on the side of his preferred foot.
#[allow(clippy::cast_precision_loss)] // cm: well inside f64 exact range
#[allow(clippy::too_many_lines)]
fn shot_candidates(
    scene: &PerceivedScene,
    pos: (i32, i32),
    (preferred_foot, own_error): (Side, f64),
    (risk_appetite, closing_cm): (f64, i64),
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> Vec<ChoiceCandidate> {
    let goal = scene.goal;
    let mut candidates = Vec::new();
    let goal_dist = distance_squared(pos, goal).isqrt();
    let shoot_range = balance.shot_range_cm.max(1);
    if goal_dist < shoot_range {
        // ADR-052: for each post, the chance this space gives with the
        // keeper where he sees him (off his line he narrows the goal;
        // leaning to a post he closes it), less the defenders who could
        // reach the line of the shot; missed, the ball is theirs by our
        // goal line. The risk is in the worth: none on top of it.
        let m = mind();
        let hurry = kick_pressure(pos, scene, balance, closing_cm);
        let keeper_at = scene.keeper.and_then(|k| scene.positions.get(&k)).copied();
        let off = keeper_at.map_or_else(
            || keeper_off(goal_dist as f64),
            |k| f64::from((k.0 - goal.0).abs()),
        );
        let loss = space_value(goal, scene.own_goal, goal);
        let keeper = scene.keeper;
        // SIM 237: the race is read from both sides. A mate on the line
        // is as much a fact as an opponent; before, filtering to opponents
        // left the other side empty and turned every reachable shot into
        // a zero. The keeper on his line is not a contender (SIM 232).
        let contenders: Vec<ds_calculator::thought::Imagined> = imagined(scene)
            .into_iter()
            .filter(|p| {
                keeper
                    .and_then(|k| scene.positions.get(&k))
                    .is_none_or(|k| *k != p.at)
            })
            .collect();
        // SIM 234: the forecast reads the power of each strike, not always
        // the strong one. The body stays the declared average (DD-108).
        let clear_of = |power: f64| shot_clear(pos, goal, &contenders, power);
        let worth_of = |chance: f64, power: f64| {
            let scores = clear_of(power) * chance;
            ((1.0 - scores) * loss)
                .mul_add(-(1.5 - risk_appetite), scores / m.thought.possession_value)
        };
        // ADR-046 §1, ADR-047: the shot is a complete phrase; both posts,
        // the keeper hiding the side he covers (ADR-047 §3).
        let aim_edge_cm = (goal_width_cm() as f64) * 0.5 * balance.aim_edge_fraction;
        // His foot's side, as he faces the goal he attacks: facing +x his
        // right is -y.
        let facing: f64 = if goal.0 >= pos.0 { 1.0 } else { -1.0 };
        let side_sign: f64 = match preferred_foot {
            Side::Right => -facing,
            Side::Left => facing,
        };
        for side in [side_sign, -side_sign] {
            for power in [balance.power_strong, balance.power_placed] {
                let edge = aim_inside(
                    goal_dist as f64,
                    (own_error, hurry, scene.strike_error_rad),
                    power,
                    aim_edge_cm,
                    scene.own_nerves,
                );
                let aim_y = side.mul_add(edge, f64::from(goal.1));
                // How far the keeper leans towards this post, at his depth.
                let shift = keeper_at.map_or(0.0, |k| side * f64::from(k.1 - goal.1));
                // His own spread (ADR-052, ADR-031): the foot he strikes
                // with, the power, the pressure he feels.
                let spread = own_spread(
                    own_error,
                    power,
                    hurry,
                    scene.strike_error_rad,
                    scene.own_nerves,
                );
                let chance = ds_calculator::thought::chance_with(
                    (goal_dist as f64, off, shift),
                    goal_cone(pos, goal),
                    (&m.kick, spread, power),
                    &m.save,
                    &m.thought,
                );
                let geom = worth_of(chance, power);
                let shot_visibility = goal_cone(pos, goal);
                candidates.push(ChoiceCandidate {
                    kind: ChoiceKind::Shoot {
                        aim_y,
                        power,
                        contact_height: 0.0,
                    },
                    geometric: geom,
                    visibility: shot_visibility,
                });
                // OI-100: the shot's height is also a choice. A high shot
                // (contact_height 1.0) is aimed nearer the bar: the same
                // chance, if it stays under it. How sure he is of that is his
                // own spread against the room under the bar, as for the post
                // (SIM 200, code audit S4: before, a fixed 0.85, a weight for
                // the kind of option that ADR-052 removes).
                let aim_h = f64::from(m.kick.aim_height_cm(1.0));
                let room = (f64::from(ds_calculator::laws::law1().goal_height_cm) - aim_h).max(0.0);
                let miss_v = goal_dist as f64 * spread;
                let under = if room + miss_v > 0.0 {
                    room / (room + miss_v)
                } else {
                    0.0
                };
                candidates.push(ChoiceCandidate {
                    kind: ChoiceKind::Shoot {
                        aim_y,
                        power,
                        contact_height: 1.0,
                    },
                    geometric: worth_of(chance * under, power),
                    visibility: shot_visibility,
                });
            }
        }
        // The lob (ADR-052): over a keeper off his line, soft and high.
        let lob = ds_calculator::thought::lob_chance(
            (goal_dist as f64, off),
            balance.power_lob,
            &m.kick,
            &m.thought,
        );
        if lob > 0.0 {
            candidates.push(ChoiceCandidate {
                kind: ChoiceKind::Shoot {
                    aim_y: f64::from(goal.1),
                    power: balance.power_lob,
                    contact_height: 1.0,
                },
                geometric: worth_of(lob, balance.power_lob),
                visibility: 1.0,
            });
        }
    }
    candidates
}

/// The best header at goal the player reads (phase 2: header as a shot).
/// Uses heading as the strike skill, no foot/run/stride, same aim/keeper read.
#[must_use]
pub fn header_shot(
    scene: &PerceivedScene,
    pos: (i32, i32),
    own_error: f64,
    (risk_appetite, closing_cm): (f64, i64),
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> Option<(f64, f64, f64)> {
    let mut s = scene.clone();
    s.strike_error_rad = 0.0;
    let best = shot_candidates(
        &s,
        pos,
        (Side::Right, own_error),
        (risk_appetite, closing_cm),
        balance,
    )
    .into_iter()
    .filter_map(|c| match c.kind {
        ChoiceKind::Shoot {
            aim_y,
            power,
            contact_height,
        } => Some((c.geometric, aim_y, power, contact_height)),
        _ => None,
    })
    // A header he reads as worth less than nothing is no header at goal
    // (SIM 209, opencode RUN 18): he brings the ball down instead, the
    // branch the engine already has. Zero is the line every other choice
    // of this reading uses; before, the best of bad headers was always
    // played, and every high ball won in the box was a shot.
    .filter(|(worth, _, _, _)| *worth > 0.0)
    .max_by(|a, b| a.0.total_cmp(&b.0))?;
    Some((best.1, best.2, best.3))
}

/// The touch onto the better foot (ADR-031, the maintainer 2026-11-16):
/// with the ball on his weaker foot he also imagines moving it onto the
/// better one, and the shot that follows, with the opponents nearer by the
/// time the touch takes. The same measure as every option: no bonus for
/// the strong foot.
fn shift_candidate(
    scene: &PerceivedScene,
    pos: (i32, i32),
    (preferred_foot, risk_appetite): (Side, f64),
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> Option<ChoiceCandidate> {
    let (strong_error, closing_cm) = scene.shift?;
    // While he touches it, each outfield opponent comes that much nearer
    // the ball: the man on him can be on the line of the shot by then.
    let mut later = scene.clone();
    for o in &scene.opponents {
        if Some(*o) == scene.keeper {
            continue;
        }
        if let Some(at) = later.positions.get_mut(o) {
            let d = distance_squared(*at, pos).isqrt().max(1);
            let step = closing_cm.min(d);
            let toward = |a: i32, b: i32| {
                a + i32::try_from((i64::from(b) - i64::from(a)) * step / d).unwrap_or(0)
            };
            *at = (toward(at.0, pos.0), toward(at.1, pos.1));
        }
    }
    let after = shot_candidates(
        &later,
        pos,
        (preferred_foot, strong_error),
        (risk_appetite, 0),
        balance,
    );
    let best = after
        .iter()
        .max_by(|a, b| a.geometric.total_cmp(&b.geometric))?;
    // Whether he keeps it through the touch: his touch across his body
    // against the nearest outfield opponent's run to the ball, the race he
    // reckons for every ball (ADR-052 §5). Lost there, the opponents have
    // the ball where he is.
    let m = mind();
    let nearest = scene
        .opponents
        .iter()
        .filter(|o| Some(**o) != scene.keeper)
        .filter_map(|o| scene.positions.get(o))
        .map(|at| distance_squared(*at, pos).isqrt())
        .min();
    #[allow(clippy::cast_precision_loss)] // cm on a pitch
    let keep = nearest.map_or(1.0, |d| {
        m.thought.race(
            closing_cm as f64,
            m.thought.believed_speed_cm_per_tick,
            (d as f64 - scene.reception.reach_cm).max(0.0),
        )
    });
    let lost = space_value(pos, scene.own_goal, scene.goal);
    Some(ChoiceCandidate {
        kind: ChoiceKind::Shift,
        geometric: ds_calculator::thought::ThoughtBalance::expected(
            keep,
            best.geometric,
            lost,
            risk_appetite,
        ),
        visibility: best.visibility,
    })
}

/// The angle of his own kick's miss as he reckons it (ADR-052, ADR-031):
/// the same the engine gives the kick, his own error widened by the power,
/// and the pressure as his own composure lets it disturb him (DD-47).
fn own_spread(own_error: f64, power: f64, pressure: f64, strike: f64, nerves: f64) -> f64 {
    let k = &mind().kick;
    (own_error * k.error_power_gain.mul_add(power, 0.5)).mul_add(
        1.0,
        k.error_pressure_rad
            .mul_add(pressure.clamp(0.0, 1.0) * nerves, strike),
    )
}

/// The angle of his own pass's miss as he reckons it (SIM 194): the shot's
/// reckoning (`own_spread`) of his pass's base miss at the power the pass
/// needs, scaled as the engine scales the pass's error from the shot's
/// (`kick.json` `pass_error_ref_rad` over `error_ref_rad`).
fn own_pass_spread(scene: &PerceivedScene, v0: f64, pressure: f64) -> f64 {
    let k = &mind().kick;
    let power = (v0 / k.speed_ref_cm_per_tick.max(1.0)).min(1.0);
    own_spread(
        scene.reception.pass_miss_rad,
        power,
        pressure,
        0.0,
        scene.own_nerves,
    ) * k.pass_error_ref_rad
        / k.error_ref_rad.max(1e-6)
}

/// Where he aims across the goal, from its centre, cm (ADR-052, he knows
/// his own foot): inside the post by the miss he expects of himself at
/// this distance and power, so a poor finisher aims nearer the middle;
/// never nearer the post than `aim_edge_cm`, never nearer the middle than
/// a quarter of it.
fn aim_inside(
    goal_dist_cm: f64,
    (own_error, pressure, strike): (f64, f64, f64),
    power: f64,
    aim_edge_cm: f64,
    nerves: f64,
) -> f64 {
    let angle = own_spread(own_error, power, pressure, strike, nerves);
    let expected_miss = goal_dist_cm * angle;
    #[allow(clippy::cast_precision_loss)] // 732 cm
    let half = goal_width_cm() as f64 * 0.5;
    // His miss is a spread (plan L0-CLOSE 11): he does not know which way
    // the contact will send it, only how wide, as well as he reads it. He
    // aims so that his widest miss, as he reckons it, still meets the
    // inside of the post: nearer the post every shot he misses goes wide,
    // farther in the keeper covers more. Before `SIM_VERSION` 91 he kept
    // half as much again, when his miss was a known offset.
    aim_edge_cm.min(
        (half
            - BALL_RADIUS_CM
            - f64::from(ds_calculator::laws::law1().post_radius_cm)
            - expected_miss)
            .max(aim_edge_cm * 0.25),
    )
}

/// ADR-051, "carry": with room in front he may carry the ball himself, in
/// the direction he chooses (plan L0-CLOSE 10a).
fn carry_candidates(
    scene: &PerceivedScene,
    pos: (i32, i32),
    opponent_positions: &[(i32, i32)],
    // The pressure fed only the candidate's `risk`, which nothing read
    // (code audit C3).
    (risk_appetite, _pressure): (f64, f64),
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> Vec<ChoiceCandidate> {
    let mut out = Vec::new();
    if scene.can_carry {
        // The direction is his (plan L0-CLOSE 10a): to goal, or into the
        // space on either side, each imagined as the carry towards goal is.
        for (i, dir) in carry_directions(pos, scene.goal).into_iter().enumerate() {
            let carry = carry_salience(
                pos,
                (scene.goal, scene.own_goal),
                dir,
                opponent_positions,
                risk_appetite,
                scene.own_pace_cm_per_tick,
                balance,
            );
            if carry.0 > 0.0 {
                out.push(ChoiceCandidate {
                    kind: if i == 0 {
                        ChoiceKind::Advance
                    } else {
                        ChoiceKind::Carry { to: carry.1 }
                    },
                    geometric: carry.0,
                    visibility: 1.0,
                });
            }
        }
    }
    out
}

/// Waiting for the moment (plan L0-CLOSE 11, ADR-056; the maintainer
/// 2026-11-13: "non vedo protezione della palla per far alzare la
/// squadra"; "pensa a cosa pensa ed immagina un giocatore"). Every choice
/// has a when: he may play now, or keep the ball, his body between it and
/// the man on him, and play at his next decision. He imagines that scene,
/// everyone he sees going as they are going (a teammate coming up, an
/// opponent getting back, a space opening or closing), and judges it with
/// the same thought he gives the scene now, every option; he gets there if
/// he keeps the ball, which the pressure on him puts at risk as much as
/// his body cannot hold it, and it is worth as much as he trusts his
/// reading of the others: he waits only for a moment clearly better than
/// this one. No weight of its own (ADR-052).
fn hold_candidate(
    scene: &PerceivedScene,
    (preferred_foot, own_error): (Side, f64),
    (risk_appetite, pressure): (f64, f64),
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> Option<ChoiceCandidate> {
    if scene.soon.is_empty() {
        return None;
    }
    // DD-6: waiting is only for a scene that changes. If nobody he sees is
    // going anywhere, his next decision is this same one, and he would hold
    // for ever (the keeper who never plays it again).
    let moving: Vec<_> = scene
        .soon
        .iter()
        .filter(|(id, at)| scene.positions.get(id).is_some_and(|now| now != *at))
        .collect();
    if moving.is_empty() {
        return None;
    }
    // The scene at his next decision: he where he is, the ball at his feet,
    // everyone he sees going as they are going; then the same thought he
    // gives the scene now, every option (ADR-052).
    let mut later = scene.clone();
    later.soon.clear();
    for &(&id, &at) in &moving {
        if id != scene.actor {
            later.positions.insert(id, at);
        }
    }
    let (ctx, _) = build_choice(&later, preferred_foot, risk_appetite, own_error, balance);
    // He can wait only for what he would recognise: the best option of
    // that scene, with how plainly he would see it.
    let best = ctx
        .candidates
        .iter()
        .max_by(|a, b| a.geometric.total_cmp(&b.geometric))?;
    // DD-9: the wait must be for a man who goes to that option. A through
    // ball to a man who is standing still is already there now; waiting for
    // it while other men wander re-projects the same unrealised scene for
    // ever (a keeper stood still for 343 ticks, seed 42).
    if !matches!(
        best.kind,
        ChoiceKind::Pass(p) | ChoiceKind::Loft(p) | ChoiceKind::Through { to: p, .. }
            if moving.iter().any(|(id, _)| **id == p)
    ) {
        return None;
    }
    let (best, seen) = (best.geometric, best.visibility);
    let keep = pressure
        .clamp(0.0, 1.0)
        .mul_add(-(1.0 - scene.shield_keep.clamp(0.0, 1.0)), 1.0);
    // What he foresees is worth as much as he trusts his reading of the
    // others; what he has now is sure.
    let trust = scene.foresight.clamp(0.0, 1.0);
    (best > 0.0).then_some(ChoiceCandidate {
        kind: ChoiceKind::Hold,
        geometric: keep * trust * best,
        visibility: seen,
    })
}

/// ADR-051, "clear": near his own goal and under pressure he may kick the
/// ball away, more readily the more he is pressed and the nearer his goal.
/// He imagines where it comes down (plan L0-CLOSE 11): long up his own
/// wing, through the middle, or across to the other wing, and who gets
/// there first, his teammates or theirs, as for a long ball (ADR-052); he
/// kicks it where it is worth most. Before `SIM_VERSION` 98 it always went
/// up his wing to no one, and came down where nobody was.
#[allow(clippy::cast_precision_loss)] // cm: well inside f64 exact range
fn clear_candidate(
    scene: &PerceivedScene,
    pos: (i32, i32),
    (risk_appetite, pressure): (f64, f64),
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> Option<ChoiceCandidate> {
    let (own_goal, goal) = (scene.own_goal, scene.goal);
    let own_dist = distance_squared(pos, own_goal).isqrt();
    // A high ball won in the air is played by choice anywhere in his own
    // half (ADR-064 step 4): the foot's zone and pressure gates are not his.
    if !scene.high_ball && (own_dist >= balance.clear_zone_cm || pressure <= 0.0) {
        return None;
    }
    let m = mind();
    let forward = if own_goal.0 == 0 { 1 } else { -1 };
    let width = own_goal.1 * 2;
    let (near, far) = if pos.1 < own_goal.1 {
        (width / 10, width - width / 10)
    } else {
        (width - width / 10, width / 10)
    };
    let x = pos.0 + forward * m.kick.clear_length_cm;
    let players = imagined(scene);
    // How far outside the line a kick aims when it goes out, for a throw
    // (SIM 125) or, behind his own goal, for a corner (DD 5). One declared
    // offset, no new number.
    let out_cm = 300;
    // Into touch on his side (SIM_VERSION 125): the ball goes out where he
    // kicks it, and the throw-in is theirs, for sure; it is worth what they
    // gain with the ball there, against what the others would give.
    let touch_y = if pos.1 < own_goal.1 { 0 } else { width };
    let touch = {
        let spot = (x, touch_y);
        let loss = space_value(spot, own_goal, goal);
        (
            ds_calculator::thought::ThoughtBalance::expected(0.0, 0.0, loss, risk_appetite),
            (
                x,
                if touch_y == 0 {
                    -out_cm
                } else {
                    width + out_cm
                },
            ),
        )
    };
    // He may also knock it behind his own goal (Law 17): a corner for them,
    // still a choice of his when every landing up the pitch is worse.
    let behind = (own_goal.0 - forward * out_cm, pos.1);
    [(x, near), (x, own_goal.1), (x, far), behind]
        .into_iter()
        .map(|landing| {
            let d = (distance_squared(pos, landing) as f64).sqrt();
            let flight = d / 1000.0 * m.kick.loft_ticks_per_10m;
            // His own pass's miss at full power (SIM 233): the engine
            // clears at full power with his technique, not a medium man's.
            // The clearance is struck under the pressure of the kick
            // (SIM 238, #3), the same the engine applies, not the wider
            // "how pressed I feel" used for the decision to clear.
            let spread = d * own_pass_spread(
                scene,
                m.kick.speed_ref_cm_per_tick,
                kick_pressure(pos, scene, balance, 0),
            );
            let spread = m.thought.run_ticks(spread, 0.0);
            let first = |mate: bool| {
                players
                    .iter()
                    .filter(|p| p.mate == mate)
                    .map(|p| p.arrival(landing).max(flight))
                    .fold(f64::INFINITY, f64::min)
            };
            let sure = m.thought.confidence(first(false) - first(true) - spread);
            let gain = space_value(landing, goal, own_goal);
            let loss = space_value(landing, own_goal, goal);
            // DD-8: past his own goal the ball is out, so nobody contests
            // the landing — the opponents get a corner, not a free ball he
            // keeps. DD-10: the danger of a corner is not a shot from the
            // flag: it is the cross into the area. Read the loss at the
            // penalty area line, a distance the Laws already declare; no
            // new number.
            let (sure, gain, loss) = if landing == behind {
                let arrival = (
                    own_goal.0 + forward * ds_calculator::laws::law1().penalty_area_depth_cm,
                    own_goal.1,
                );
                (0.0, 0.0, space_value(arrival, own_goal, goal))
            } else {
                (sure, gain, loss)
            };
            // The same measure as every other option (ADR-052 §3, §6): what
            // it gains where it comes down, what it loses if they get there
            // first. Before, a clearance also earned the danger of losing
            // the ball where he stood, a bonus no other option had, though a
            // pass that arrives takes the ball away from there too.
            let worth =
                ds_calculator::thought::ThoughtBalance::expected(sure, gain, loss, risk_appetite);
            (worth, landing)
        })
        .chain(std::iter::once(touch))
        // The least bad of his landings, before the worth is cut at nothing
        // (a clearance is chosen when nothing better is left).
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(geometric, to)| ChoiceCandidate {
            kind: ChoiceKind::Clear { to },
            geometric,
            visibility: 1.0,
        })
}

/// Where a ground pass meets a teammate running (plan L0-CLOSE 11).
///
/// The passer plays it into his run, where he will be when it arrives. The pass
/// is weighed to arrive rolling at `arrive` cm/tick (ADR-052, the engine's
/// own weighing), so it starts at `arrive + d (1 - keep)` and takes
/// `ln(arrive / v0) / ln(keep)` ticks over `d`; standing, it is where he is.
#[must_use]
pub fn lead_point(
    from: (i32, i32),
    at: (i32, i32),
    motion: (i16, i16),
    (keep, arrive, strongest): (f64, f64, f64),
) -> (i32, i32) {
    if motion == (0, 0) || keep <= 0.0 || keep >= 1.0 || arrive <= 0.0 {
        return at;
    }
    let mut to = at;
    for _ in 0..3 {
        #[allow(clippy::cast_precision_loss)]
        let d = (distance_squared(from, to) as f64).sqrt();
        let v0 = d.mul_add(1.0 - keep, arrive).min(strongest.max(arrive));
        let ticks = dmath::log(arrive / v0, keep);
        #[allow(clippy::cast_possible_truncation)]
        let ahead = |p: i32, v: i16| f64::from(v).mul_add(ticks, f64::from(p)).round() as i32;
        to = (ahead(at.0, motion.0), ahead(at.1, motion.1));
    }
    to
}

/// Where a ground pass from `from` to `to` is lost if missed: in his own
/// goal if it rolls on there (`runs_into_goal`), else where it was cut.
fn missed_at(
    scene: &PerceivedScene,
    from: (i32, i32),
    to: (i32, i32),
    cut: (i32, i32),
) -> (i32, i32) {
    let run_on = mind().kick.pass_arrive_cm_per_tick / (1.0 - scene.ground_keep).max(0.001);
    if runs_into_goal(from, to, scene.own_goal, run_on) {
        scene.own_goal
    } else {
        cut
    }
}

/// Whether a ground pass from `from` to `to`, missed there, rolls on into the
/// goal at `goal` (its line crosses the goal line between the posts within
/// `run_on` cm beyond `to`): the back pass that, missed, is a goal.
#[allow(clippy::cast_precision_loss)] // cm on a pitch
fn runs_into_goal(from: (i32, i32), to: (i32, i32), goal: (i32, i32), run_on: f64) -> bool {
    let (dx, dy) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
    let towards = f64::from(goal.0 - to.0);
    if dx.abs() < 1.0 || towards.signum() != dx.signum() {
        return false;
    }
    // How far along the line beyond `to` it meets the goal line.
    let s = towards / dx;
    let beyond = s * dmath::hypot(dx, dy);
    let y = s.mul_add(dy, f64::from(to.1));
    beyond <= run_on && (y - f64::from(goal.1)).abs() <= goal_width_cm() as f64 / 2.0
}

/// Where he plays a ground pass to `id`, standing at `here`: into his run
/// if he sees him running (`lead_point`).
fn into_the_run(
    scene: &PerceivedScene,
    id: PlayerId,
    from: (i32, i32),
    here: (i32, i32),
) -> (i32, i32) {
    let k = &mind().kick;
    scene.motion.get(&id).map_or(here, |v| {
        lead_point(
            from,
            here,
            *v,
            (
                scene.ground_keep,
                k.pass_arrive_cm_per_tick,
                k.speed(1.0, 0.5),
            ),
        )
    })
}

/// OI-116 (A): one more step of the same thought (ADR-052, ADR-101). The
/// passer imagines the mate with the ball at his feet where it arrives, in
/// the scene he already sees, and reads the best pass that mate would then
/// have. No new number, no weight, no choice taken away: every option stays
/// open to the receiver. Only one level is followed — a thought bounded to
/// the next decision, as holding the ball is (ADR-052 §4).
fn receiver_best_pass(
    scene: &PerceivedScene,
    id: PlayerId,
    at: (i32, i32),
    risk_appetite: f64,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> f64 {
    let mut later = scene.clone();
    later.actor = id;
    later.positions.insert(id, at);
    later.ball_foot = None;
    later.shift = None;
    // The mate with the ball is another actor: his next pass is read with
    // what this passer believes of that man's kick (SIM 190), not with the
    // passer's own miss. His composure is his too (SIM 244): under pressure
    // the imagined pass spreads by his nerves, not by the passer's.
    if let Some(miss) = scene.reception.pass_miss_by_mate.get(&id) {
        later.reception.pass_miss_rad = *miss;
    }
    if let Some(nerves) = scene.reception.pass_nerves_by_mate.get(&id) {
        later.own_nerves = *nerves;
    }
    later.runs.remove(&id);
    later.run_pace.remove(&id);
    let opponent_positions: Vec<(i32, i32)> = later
        .opponents
        .iter()
        .filter_map(|o| later.positions.get(o).copied())
        .collect();
    let pressure = pressure_on(at, &later, balance);
    let (passes, _) = pass_candidates(
        &later,
        at,
        &opponent_positions,
        risk_appetite,
        pressure,
        balance,
        false,
    );
    passes.iter().map(|c| c.geometric).fold(0.0, f64::max)
}

/// The pass candidates (ADR-040, ADR-050): every teammate he sees,
/// read for his freedom, the lane, the distance and what the pass brings;
/// and each receiver's freedom, carried to `resolve_pass`.
#[allow(clippy::cast_precision_loss)] // cm: well inside f64 exact range
#[allow(clippy::too_many_lines)] // one candidate per kind of pass, each imagined
fn pass_candidates(
    scene: &PerceivedScene,
    pos: (i32, i32),
    opponent_positions: &[(i32, i32)],
    risk_appetite: f64,
    pressure: f64,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
    lookahead: bool,
) -> (Vec<ChoiceCandidate>, BTreeMap<PlayerId, i64>) {
    let attacker = scene.actor;
    let goal = scene.goal;
    let teammates: &[PlayerId] = &scene.teammates;
    let opponents: &[PlayerId] = &scene.opponents;
    // One reading of their lines for every candidate of this scene.
    let opponent_lines = scene_lines(scene);
    let mut candidates = Vec::new();
    let mut freedoms = BTreeMap::new();
    let imagined_players = imagined(scene);
    let players = &imagined_players[..];
    for id in teammates {
        if *id == attacker {
            continue;
        }
        let Some(here) = scene.positions.get(id).copied() else {
            continue;
        };
        // Into his run, if he sees him running (plan L0-CLOSE 11).
        let m = mind();
        let tpos = into_the_run(scene, *id, pos, here);
        let freedom = opponents
            .iter()
            .filter_map(|o| scene.positions.get(o).copied())
            .map(|opos| distance_squared(tpos, opos).isqrt())
            .min()
            .unwrap_or(i64::MAX);
        // DD-81 (LUNA): a marked mate stays a ground-pass option. The
        // prototype's gate took the choice away; ADR-040 already grades
        // the same room by `freedom_share`, so he can pick the wall pass
        // or the lay-off when the moment calls for it. The air branch
        // never had the gate (OI-102, SIM 149).
        // ADR-040: salience, not probability. freedom x line x distance.
        let lq = line_quality(pos, tpos, opponent_positions);
        // ADR-052: he imagines the pass, weighed to arrive rolling, and who
        // reaches it first along its path; it is worth what it reaches.
        let d = distance_squared(pos, tpos).isqrt() as f64;
        let v0 = m.kick.weighed_pass_speed(d, scene.ground_keep);
        let forecast = ds_calculator::thought::who_first(
            pos,
            tpos,
            (v0, scene.ground_keep),
            players,
            m.thought.forecast_step_cm,
        );
        let gain_at = if forecast.first.is_some_and(|i| players[i].mate) {
            forecast.at
        } else {
            tpos
        };
        // If his teammate misses it, the ball rolls on: into his own goal,
        // if its line goes there before it stops (plan L0-CLOSE 11, OI-98).
        let loss_at = missed_at(scene, pos, tpos, forecast.at);
        // He imagines the touch too, where the ball reaches him (ADR-058).
        // The line he reads is the one he perceives (offside_to, ADR-062),
        // remembered positions included: not seeing the two men this tick
        // does not take the pass away (DD?-88).
        let clean =
            controls_ground(scene, players, *id, (tpos, d, v0)) && !offside_to(scene, pos, here);
        let space = space_value(gain_at, scene.goal, scene.own_goal);
        // OI-116 (A): a man who will have a good pass is worth more than a
        // man marked in the same place. The first pass keeps its own line
        // credit; the receiver's next pass is worth its own reading. DD 2:
        // room at the arrival grades that gain, as ADR-040 says of salience.
        let gain = (if lookahead && clean {
            space.max(receiver_best_pass(scene, *id, tpos, risk_appetite, balance))
        } else {
            space
        }) * freedom_share(freedom);
        // His ball drifts across its line by as much as his own miss
        // (SIM 194, `resolve_pass`: `distance x error x contact`, the
        // contact anywhere across it): the share of it that stays within his
        // man's reach finds him; the rest runs on, missed.
        let across = d * own_pass_spread(scene, v0, pass_error_pressure(pos, scene, balance));
        // While it rolls he goes to it (his reach, and the ground he covers
        // once he has reacted, at the pace the passer believes).
        let rolling = m.kick.rolling_ticks(d, v0, scene.ground_keep);
        let cover = m
            .thought
            .covered_cm((rolling - m.thought.believed_reaction_ticks).max(0.0), 0.0);
        let found = scene.reception.ball_reach.get(id).map_or(1.0, |reach| {
            let within = reach + cover;
            if across > within {
                within / across
            } else {
                1.0
            }
        });
        let geom = worth_of(
            scene,
            if clean {
                sure(players, &forecast) * found
            } else {
                0.0
            },
            gain_at,
            gain * line_break(pos, gain_at, &opponent_lines.0, opponent_lines.1),
            loss_at,
            risk_appetite,
        );
        let _ = (goal, pressure, balance);
        candidates.push(ChoiceCandidate {
            kind: ChoiceKind::Pass(*id),
            geometric: geom,
            visibility: lq,
        });
        // The lofted pass goes over the line, so the lane does not count,
        // and it reaches farther; it is less precise and harder to control
        // (`loft_salience`). A teammate too far for a ground pass may be
        // found in the air (ADR-051, the long ball, the switch, the cross).
        // The engine plays a lofted ball to where the man is now, not into
        // his run: the same target here (SIM 200, code audit S2; before, it
        // was valued at the run's lead point the ground pass reckons).
        let tpos = here;
        #[allow(clippy::cast_precision_loss)] // cm on a pitch
        let d = distance_squared(pos, here).isqrt() as f64;
        // The engine zeroed the receiver's run for a loft (thought.rs): its
        // error is weighed to THIS distance, not to the ground pass's lead
        // point. One v0 per kick, not one for two different targets.
        let v0 = m.kick.weighed_pass_speed(d, scene.ground_keep);
        if d >= balance.loft_min_cm as f64 {
            // In the air it goes over the lines; who is first where it
            // lands, after its flight, less the spread of a long kick.
            let flight = d / 1000.0 * m.kick.loft_ticks_per_10m;
            // The same reckoned miss as his ground pass (SIM 233): a
            // medium kicker's error would let a poor passer trust a long
            // ball he cannot strike and a good one underrate his own.
            // The loft is struck under the kick's pressure, as the engine
            // resolves every pass (SIM 238, #3); `pressure` stays the felt
            // pressure that grades the decision, not the error of this kick.
            let spread = m.thought.run_ticks(
                d * own_pass_spread(scene, v0, pass_error_pressure(pos, scene, balance)),
                0.0,
            );
            let arrival = |p: &ds_calculator::thought::Imagined| p.arrival(tpos).max(flight);
            let best = |mate: bool| {
                players
                    .iter()
                    .filter(|p| p.mate == mate)
                    .map(arrival)
                    .fold(f64::INFINITY, f64::min)
            };
            let margin = best(false) - best(true) - spread;
            // Both there when it comes down (OI-102, SIM 149): the ball is
            // not his to control but to win in the air, against the best
            // in the air of the opponents who get there; won, it is his
            // side's, and the race is only whether he gets there. Before,
            // the passer weighed only the control, and with a man on him
            // the long ball to the target man was worth nothing.
            let contested = best(true) <= flight && best(false) <= flight;
            // DD-86: the kicker often loses the header in a real match, so
            // strength in the air grades a contested loft (as room grades a
            // marked receiver, ADR-040) instead of taking the option away.
            let wins = || {
                let mine = scene.reception.aerial.get(id).copied().unwrap_or(0.0);
                scene
                    .opponents
                    .iter()
                    .filter_map(|o| scene.positions.get(o).map(|at| (o, *at)))
                    .filter(|(o, at)| seen_arrival(scene, **o, *at, tpos) <= flight)
                    .all(|(o, _)| scene.reception.aerial.get(o).copied().unwrap_or(0.0) < mine)
            };
            let aerial_share = || {
                let mine = scene.reception.aerial.get(id).copied().unwrap_or(0.0);
                let rival = scene
                    .opponents
                    .iter()
                    .filter_map(|o| scene.positions.get(o).map(|at| (o, *at)))
                    .filter(|(o, at)| seen_arrival(scene, **o, *at, tpos) <= flight)
                    .filter_map(|(o, _)| scene.reception.aerial.get(o).copied())
                    .fold(0.0, f64::max);
                if mine + rival > 0.0 {
                    mine / (mine + rival)
                } else {
                    m.thought.confidence(0.0)
                }
            };
            // His kick goes long by his own miss (SIM 194, `resolve_pass`:
            // the lofted pass carries `distance x (1 + error)`): if that
            // takes it over his own goal line between the posts, he sees the
            // ball in his own net, not at his man's feet.
            let long = d * own_pass_spread(scene, v0, pass_error_pressure(pos, scene, balance));
            // DD 2: the lofted ball is valued at where it lands (ADR-101 /
            // SIM 213), so the room that grades it is the room there. No
            // lookahead past the landing, as ADR-101 requires.
            #[allow(clippy::cast_precision_loss)] // cm on a pitch
            let landing_freedom = opponents
                .iter()
                .filter_map(|o| scene.positions.get(o).copied())
                .map(|opos| distance_squared(tpos, opos).isqrt())
                .min()
                .unwrap_or(i64::MAX);
            #[allow(clippy::cast_precision_loss)] // cm on a pitch
            let sure = if offside_to(scene, pos, here)
                || runs_into_goal(pos, tpos, scene.own_goal, long)
            {
                0.0
            } else if contested {
                if wins() {
                    // Won, it is his if it falls where he is: less the
                    // spread of a long kick (as before DD-86).
                    m.thought.confidence(-spread)
                } else {
                    // He may lose the header and still loft: grade the
                    // option by the imagined air force (DD-86) instead
                    // of taking it away.
                    m.thought.confidence(-spread) * aerial_share()
                }
            } else if controls_lofted(scene, players, *id, (tpos, d, flight)) {
                // Where it comes down he must control it at the speed the
                // air left it, with whoever has run there meanwhile
                // (ADR-058).
                m.thought.confidence(margin)
            } else {
                0.0
            };
            // ADR-101 §Conseguenze left the lofted branch out of OI-116 (SIM
            // 213, DD-76); its amendment of 2026-12-01 (DD-133) brings the
            // controlled loft in, below.
            // DD 2 grades the room where the ball lands when he must control
            // it there (ADR-058). In a contested air ball the marker is
            // already read by `wins`/`aerial_share` (OI-102, DD-86): grading
            // him again would count the same man twice and kill the option.
            let room = if contested {
                1.0
            } else {
                freedom_share(landing_freedom)
            };
            // DD-133 (ADR-101 amendment, SIM 259): a ball he controls where
            // it comes down is worth his next pass too, read as for the
            // ground pass: the same mate with the ball where it arrives,
            // whether it came along the ground or through the air. A
            // contested ball stays worth its landing: won in the air it is
            // a header or a knock-down, not a ball at his feet. A missed
            // ball that runs out is the opponents' restart (DD-132), the
            // objection that removed SIM 210's lookahead.
            let landing = space_value(tpos, scene.goal, scene.own_goal);
            let there = if lookahead && !contested && sure > 0.0 {
                landing.max(receiver_best_pass(scene, *id, tpos, risk_appetite, balance))
            } else {
                landing
            };
            let gain = there * line_break(pos, tpos, &opponent_lines.0, opponent_lines.1) * room;
            let geom = worth_of(
                scene,
                sure,
                tpos,
                gain,
                lofted_missed_at(scene, pos, tpos, flight),
                risk_appetite,
            );
            candidates.push(ChoiceCandidate {
                kind: ChoiceKind::Loft(*id),
                geometric: geom,
                visibility: 1.0,
            });
        }
        freedoms.insert(*id, freedom);
    }
    candidates.extend(through_candidates(
        scene,
        pos,
        players,
        risk_appetite,
        &opponent_lines,
    ));
    (candidates, freedoms)
}

/// The through ball (plan L0-CLOSE 10a, ADR-052): for each teammate he sees
/// attacking the depth, the ball played to where they arrive together (his
/// run's point, pushed forward by the ground he covers while the ball
/// rolls there), worth who reaches it first, as any pass.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // cm on a pitch
fn through_candidates(
    scene: &PerceivedScene,
    pos: (i32, i32),
    players: &[ds_calculator::thought::Imagined],
    risk_appetite: f64,
    opponent_lines: &(Lines, i32),
) -> Vec<ChoiceCandidate> {
    let m = mind();
    let mut out = Vec::new();
    let dir: f64 = if scene.goal.0 >= pos.0 { 1.0 } else { -1.0 };
    for (id, run_to) in &scene.runs {
        let Some(at_now) = scene.positions.get(id).copied() else {
            continue;
        };
        // SIM 179: the meeting point moves by the pace he believes of this
        // runner, not the generic pace. Different pairs read one run to
        // different points (ADR-094).
        let pace = scene
            .run_pace
            .get(id)
            .copied()
            .unwrap_or(m.thought.believed_speed_cm_per_tick)
            .max(1.0);
        let d = dmath::hypot(f64::from(run_to.0 - pos.0), f64::from(run_to.1 - pos.1));
        let v0 = m.kick.weighed_pass_speed(d, scene.ground_keep);
        let ball_ticks =
            ds_calculator::thought::ball_ticks(d, v0, scene.ground_keep).unwrap_or(d / v0);
        let his = dmath::hypot(
            f64::from(run_to.0 - at_now.0),
            f64::from(run_to.1 - at_now.1),
        );
        let lead = (pace.mul_add(ball_ticks, -his)).clamp(0.0, 2000.0);
        let at = (dir.mul_add(lead, f64::from(run_to.0)) as i32, run_to.1);
        let d_at = dmath::hypot(f64::from(at.0 - pos.0), f64::from(at.1 - pos.1));
        let v_at = m.kick.weighed_pass_speed(d_at, scene.ground_keep);
        let forecast = ds_calculator::thought::who_first(
            pos,
            at,
            (v_at, scene.ground_keep),
            players,
            m.thought.forecast_step_cm,
        );
        // Offside is judged where he is as the ball is played (Law 11).
        let onside = !offside_to(scene, pos, at_now);
        let geom = worth(
            scene,
            pos,
            if onside {
                sure(players, &forecast)
            } else {
                0.0
            },
            at,
            forecast.at,
            risk_appetite,
            opponent_lines,
        );
        out.push(ChoiceCandidate {
            kind: ChoiceKind::Through { to: *id, at },
            geometric: geom,
            visibility: 1.0,
        });
    }
    out
}

/// Builds the choice context for `attacker` from the scene, and the
/// freedom of each pass receiver (carried to `resolve_pass`).
///
/// The geometric score and the risk of each option are derived here,
/// geometrically, from positions and distances (ADR-028 §3: derived
/// values are admitted in code). The cognitive latents do not enter
/// here: `resolve_choice` reads them through the custodian. See
/// `crate::choice` for the selection.
///
/// Options, in the order they are built:
/// - one `Pass { receiver }` for each teammate he sees: room grades the
///   worth (`freedom_share`, ADR-040), it does not remove the option
///   (DD-81).
/// - one `Shoot` if the attacker is within `shot_range_cm` (balance) of the
///   goal; geometric falls with distance, risk rises with it.
/// - one `Advance` fallback only if no other candidate exists (the
///   actor carries the ball; `resolve_choice` turns `0.0` into
///   `Advance` via the clarity threshold);
///   geometric = 0.0, risk = 0.5 (declared defaults).
///
/// `freedom_cm` is returned alongside, keyed by receiver, so the
/// caller can pass it to `resolve_pass` after the choice.
#[must_use]
#[allow(clippy::cast_precision_loss)] // distances in cm: well inside f64's exact range (2^52)
#[allow(clippy::too_many_lines)] // one early return for each dead-ball Law (14, 15)
pub fn build_choice(
    scene: &PerceivedScene,
    preferred_foot: Side,
    risk_appetite: f64,
    own_error: f64,
    balance: &ds_calculator::shot_choice::ShotChoiceBalance,
) -> (ChoiceContext, BTreeMap<PlayerId, i64>) {
    let attacker = scene.actor;
    let opponents: &[PlayerId] = &scene.opponents;

    let mut candidates = Vec::new();
    let mut freedoms = BTreeMap::new();

    let Some(pos) = scene.positions.get(&attacker).copied() else {
        return (
            ChoiceContext {
                actor: attacker,
                can_carry: scene.can_carry,
                candidates: vec![ChoiceCandidate {
                    kind: ChoiceKind::Advance,
                    geometric: 1.0,
                    visibility: 1.0,
                }],
            },
            freedoms,
        );
    };

    let pressure = pressure_on(pos, scene, balance);
    candidates.extend(shot_candidates(
        scene,
        pos,
        (scene.ball_foot.unwrap_or(preferred_foot), own_error),
        (risk_appetite, 0),
        balance,
    ));
    if !scene.dead_ball {
        candidates.extend(shift_candidate(
            scene,
            pos,
            (preferred_foot, risk_appetite),
            balance,
        ));
    }
    if scene.penalty_kick && !candidates.is_empty() {
        // A penalty is a shot (Law 14): nobody is ahead of the ball.
        return (
            ChoiceContext {
                actor: attacker,
                can_carry: false,
                candidates,
            },
            freedoms,
        );
    }

    let opponent_positions: Vec<(i32, i32)> = opponents
        .iter()
        .filter_map(|o| scene.positions.get(o).copied())
        .collect();
    let (passes, pass_freedoms) = pass_candidates(
        scene,
        pos,
        &opponent_positions,
        risk_appetite,
        pressure,
        balance,
        true,
    );
    if scene.throw_in && !passes.is_empty() {
        // Law 15: a throw to a mate; he still reads whom, but cannot shoot.
        return (
            ChoiceContext {
                actor: attacker,
                can_carry: false,
                candidates: passes,
            },
            pass_freedoms,
        );
    }
    candidates.extend(passes);
    freedoms.extend(pass_freedoms);

    // ADR-051, "carry": with room in front he may carry the ball himself,
    // an option like the others (before `SIM_VERSION` 54 only the
    // fallback when nothing was clear, and the carrier passed as soon as
    // he received).
    if !scene.dead_ball {
        candidates.extend(carry_candidates(
            scene,
            pos,
            &opponent_positions,
            (risk_appetite, pressure),
            balance,
        ));
        candidates.extend(hold_candidate(
            scene,
            (preferred_foot, own_error),
            (risk_appetite, pressure),
            balance,
        ));
    }
    candidates.extend(clear_candidate(
        scene,
        pos,
        (risk_appetite, pressure),
        balance,
    ));
    // Fallback: no candidate (no teammate with enough freedom, no shot in
    // range, no room): the clarity threshold in `resolve_choice` turns
    // this into `ChoiceKind::Advance` (ADR-040 note 2026-11-09). On a dead
    // ball that would be running with it, so he kicks it up the pitch with
    // the clearance distance already declared in `kick.json` (DD-104).
    if candidates.is_empty() {
        let kind = if scene.dead_ball {
            let forward = if scene.own_goal.0 == 0 { 1 } else { -1 };
            ChoiceKind::Clear {
                to: (pos.0 + forward * mind().kick.clear_length_cm, pos.1),
            }
        } else {
            ChoiceKind::Advance
        };
        candidates.push(ChoiceCandidate {
            kind,
            geometric: 0.0,
            visibility: 1.0,
        });
    }
    (
        ChoiceContext {
            actor: attacker,
            candidates,
            can_carry: scene.can_carry,
        },
        freedoms,
    )
}

#[cfg(test)]
mod geometry_tests {
    use super::*;

    #[test]
    fn point_to_segment_distance_is_zero_on_the_segment() {
        let d = point_to_segment_distance_cm((0, 0), (10, 0), (5, 0));
        assert!(d < 1.0, "on the segment: {d}");
    }

    #[test]
    fn point_to_segment_distance_is_the_perpendicular_distance() {
        let d = point_to_segment_distance_cm((0, 0), (10, 0), (5, 3));
        assert!((d - 3.0).abs() < 1.0, "perpendicular: {d}");
    }

    #[test]
    fn point_to_segment_distance_uses_the_endpoint_beyond_the_segment() {
        let d = point_to_segment_distance_cm((0, 0), (10, 0), (13, 4));
        assert!((d - 5.0).abs() < 1.0, "endpoint: {d}");
    }
}

#[cfg(test)]
mod lines_tests {
    use super::*;

    /// Three lines of a 4-4-2, read from where they stand: the two forwards
    /// are the first pressure line, the four in the middle the midfield,
    /// the four at the back the last.
    #[test]
    fn the_opponents_lines_are_read_from_their_depths() {
        let mut them = Vec::new();
        for (x, ys) in [
            (4000, vec![2000, 4800]),
            (6200, vec![1000, 2400, 4400, 5800]),
            (8500, vec![1000, 2400, 4400, 5800]),
        ] {
            for y in ys {
                them.push((x, y));
            }
        }
        assert_eq!(
            lines(&them, 1),
            Lines {
                first: Some(4000),
                middle: Some(6200),
                last: Some(8500)
            }
        );
    }

    /// Four repartitions still read as three lines: the nearest two merge,
    /// the gaps between the repartitions stay.
    #[test]
    fn four_repartitions_are_three_lines() {
        let them = [(4000, 3400), (5200, 3400), (6000, 3400), (8500, 3400)];
        assert_eq!(
            lines(&them, 1),
            Lines {
                first: Some(4000),
                middle: Some(5600),
                last: Some(8500)
            }
        );
    }

    /// The same lines read from the other end: the first pressure line is
    /// then the one with the greatest `x`.
    #[test]
    fn the_lines_follow_the_direction_of_attack() {
        let them = [(4000, 3400), (6200, 3400), (8500, 3400)];
        let read = lines(&them, -1);
        assert_eq!(read.first, Some(8500));
        assert_eq!(read.middle, Some(6200));
        assert_eq!(read.last, Some(4000));
    }

    /// A line broken is a line the opponents must recover (ADR-052 §3):
    /// depth only, and never the same line twice.
    #[test]
    fn a_pass_breaks_only_the_lines_it_goes_past() {
        let read = lines(&[(4000, 3400), (6200, 3400), (8500, 3400)], 1);
        assert_eq!(lines_broken((3000, 3400), (7000, 3400), &read, 1), 2);
        assert_eq!(lines_broken((3000, 3400), (5000, 3400), &read, 1), 1);
        assert_eq!(lines_broken((7000, 3400), (5000, 3400), &read, 1), 0);
        assert_eq!(lines_broken((3000, 1000), (3000, 6000), &read, 1), 0);
        let one = lines(&[(6200, 3400)], 1);
        assert_eq!(lines_broken((3000, 3400), (8500, 3400), &one, 1), 1);
    }

    /// Twin of the pass: the same ball, the same receiver, only a line of
    /// theirs moves out of the way. What the pass reaches is worth more
    /// when it breaks the line (ADR-052 §3).
    #[test]
    fn the_same_pass_is_worth_more_when_it_breaks_a_line() {
        let read = |line: Option<i32>| {
            let mut v = vec![(8500, 1000), (8500, 5800)];
            if let Some(x) = line {
                v.push((x, 3400));
            }
            lines(&v, 1)
        };
        let gain = |l: Lines| line_break((3000, 3400), (7000, 3400), &l, 1);
        let (with, without) = (gain(read(Some(6200))), gain(read(None)));
        assert!(with > without, "break {with} plain {without}");
    }
}

#[cfg(test)]
mod shot_perception_tests {
    use super::*;

    fn scene_with(keeper_y: Option<i32>) -> PerceivedScene {
        let shooter = PlayerId::new(1, 0);
        let keeper = PlayerId::new(100, 0);
        let mut positions = BTreeMap::new();
        positions.insert(shooter, (9000, 3400));
        if let Some(y) = keeper_y {
            positions.insert(keeper, (10500, y));
        }
        PerceivedScene {
            own_pace_cm_per_tick: 0.0,
            ball_foot: None,
            shift: None,
            actor: shooter,
            teammates: vec![shooter],
            opponents: if keeper_y.is_some() {
                vec![keeper]
            } else {
                vec![]
            },
            positions,
            goal: (10500, 3400),
            own_goal: (0, 3400),
            ground_keep: 0.957,
            keeper: keeper_y.map(|_| keeper),
            keeper_reach_cm: 90.0,
            can_carry: true,
            penalty_kick: false,
            throw_in: false,
            dead_ball: false,
            high_ball: false,
            runs: BTreeMap::new(),
            run_pace: BTreeMap::new(),
            horizon_cm: f64::MAX,
            strike_error_rad: 0.0,
            own_nerves: 1.0,
            soon: BTreeMap::new(),
            shield_keep: 0.0,
            foresight: 1.0,
            motion: BTreeMap::new(),
            level_share: 0.0,
            reception: ReceptionReckoning::default(),
        }
    }

    /// Twin test (DD-132, SIM 258): a long ball nobody takes runs on and
    /// may leave the pitch. The same loft from the same spot, landing 3 m
    /// from the touchline or 30 m from it, along the same line: only where
    /// it comes down changes. Near the line it runs out and the opponents'
    /// ball is a throw-in on the touchline; before, it was always theirs
    /// where it came down, in play.
    #[test]
    fn a_long_ball_missed_near_the_touchline_is_their_throw_in() {
        let mut s = scene_with(Some(3400));
        // The engine's own air, as the match gives it.
        s.reception.air_keep = mind().thought.air_keep;
        let from = (5000, 3300);
        let flight = 15.0;
        let near = lofted_missed_at(&s, from, (8000, 300), flight);
        assert_eq!(near.1, 0, "near the line it goes out: {near:?}");
        let inside = lofted_missed_at(&s, from, (5900, 2400), flight);
        assert_eq!(inside, (5900, 2400), "far from the line it stops in play");
    }

    /// Twin test (DD-130, SIM 256): the space nearest the goal is worth
    /// the most. Two spaces on the goal's centre line, one in the six-yard
    /// box and one at the edge of the area; only the distance changes.
    /// Before, the keeper he imagined stood 5 m off his line as the ball
    /// came near, on the shooter himself, and the six-yard box was worth
    /// no chance at all, less than the edge of the area.
    #[test]
    fn the_six_yard_box_is_worth_more_than_the_edge_of_the_area() {
        let (goal, own) = ((10500, 3400), (0, 3400));
        let near = space_value((10000, 3400), goal, own);
        let edge = space_value((8900, 3400), goal, own);
        assert!(near > edge, "six-yard box {near} against the edge {edge}");
    }

    /// Twin test (LUNA, ADR-052, SIM 190): the pass to a mate is worth the
    /// next pass that mate would have. Same passer, same mate, same place;
    /// only the passer's own passing miss changes. The imagined receiver is
    /// another man, so his next kick must be read with what the passer
    /// believes of *him*, not with the passer's foot. Before, the lookahead
    /// reused `pass_miss_rad` and a passer with a bad touch made every mate
    /// look like a bad passer.
    #[test]
    fn the_receiver_is_imagined_with_his_own_kick_not_the_passer_kick() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let passer = PlayerId::new(1, 0);
        let mate = PlayerId::new(7, 0);
        let mut s = scene_with(None);
        // Near enough that no loft is offered: only the ground pass is
        // left, the one whose drift the believed miss can change.
        s.positions.insert(mate, (7300, 3400));
        s.teammates.push(mate);
        // A finite reach is what lets his own spread cut the pass's worth.
        s.reception.ball_reach.insert(passer, 1.0);
        let at = (7300, 3400);
        s.reception.pass_miss_by_mate.insert(mate, 0.0);
        s.reception.pass_miss_rad = 0.0;
        let fine = receiver_best_pass(&s, mate, at, 0.5, &balance);
        s.reception.pass_miss_rad = 1.0;
        let poor = receiver_best_pass(&s, mate, at, 0.5, &balance);
        assert!(
            fine > 0.0 && poor > 0.0,
            "the mate must have a pass worth imagining: {fine}, {poor}"
        );
        assert_eq!(fine, poor, "the passer's own foot is not the mate's foot");
        // The belief is used: a mate believed to mis-kick has a worse pass.
        s.reception.pass_miss_by_mate.insert(mate, 1.0);
        let wide = receiver_best_pass(&s, mate, at, 0.5, &balance);
        assert!(
            wide < poor,
            "a mate believed to mis-kick has a worse next pass: {wide} vs {poor}"
        );
    }

    /// Twin test (LUNA, DD-47, SIM 244): the mate with the ball is another
    /// man, so his next kick spreads under pressure by *his* composure, not
    /// by the passer's. Same scene, same technique, same opponents; only
    /// the passer's nerves and then the mate's believed nerves change. The
    /// pass is short (no loft) and its receiver has no reach, so the only
    /// candidate is a ground pass whose drift under pressure is cut by the
    /// receiver's control radius; before, changing the mate's composure did
    /// nothing and the passer's composure moved his imagined kick.
    #[test]
    fn the_receiver_is_imagined_with_his_own_nerves_not_the_passer_nerves() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let passer = PlayerId::new(1, 0);
        let mate = PlayerId::new(7, 0);
        let rival = PlayerId::new(100, 0);
        let at = (8300, 3400);
        let mut s = scene_with(None);
        s.positions.insert(passer, (9000, 3400));
        s.positions.insert(mate, at);
        // On the imagined kicker: the pass he is about to play is under
        // pressure, the only case where composure changes his spread.
        s.positions.insert(rival, (8420, 3400));
        s.teammates = vec![passer, mate];
        s.opponents = vec![rival];
        // A bad touch makes the drift wide enough that the receiver's reach
        // — here none — can miss it; only the pressured part then moves.
        s.reception.pass_miss_by_mate.insert(mate, 0.5);
        s.reception.ball_reach.insert(passer, 0.0);
        s.reception.pass_nerves_by_mate.insert(mate, 2.0);
        s.own_nerves = 0.0;
        let calm_passer = receiver_best_pass(&s, mate, at, 0.5, &balance);
        s.own_nerves = 2.0;
        let nervous_passer = receiver_best_pass(&s, mate, at, 0.5, &balance);
        assert_eq!(
            calm_passer, nervous_passer,
            "the passer's composure is not the mate's composure"
        );
        s.reception.pass_nerves_by_mate.insert(mate, 0.0);
        let calm_mate = receiver_best_pass(&s, mate, at, 0.5, &balance);
        assert!(
            calm_mate > calm_passer,
            "a mate believed calm has a better next pass: {calm_mate} vs {calm_passer}"
        );
    }

    /// P1 (`SIM_VERSION` 110): a lofted pass back towards his own goal,
    /// missed where it comes down, runs on into the net, and he sees it; one
    /// played away from his goal is lost where it comes down.
    #[test]
    fn a_missed_lofted_back_pass_runs_into_his_goal() {
        let mut s = scene_with(None);
        s.reception.air_keep = 0.99;
        let flight = 2200.0 / 1000.0 * 6.0;
        assert_eq!(
            lofted_missed_at(&s, (2400, 3400), (300, 3400), flight),
            s.own_goal
        );
        assert_eq!(
            lofted_missed_at(&s, (2400, 3400), (4600, 3400), flight),
            (4600, 3400)
        );
    }

    /// P1 (ADR-062, `SIM_VERSION` 113; Oudejans et al. 2000): the line as
    /// his eye projects it. From the wing, short of the line, a man truly
    /// beyond it but far across the pitch looks level with the defender
    /// (read onside); level with the defender himself, the passer reads
    /// it right.
    #[test]
    fn the_line_is_read_as_the_eye_projects_it() {
        let mut s = scene_with(Some(3400));
        let defender = PlayerId::new(101, 0);
        s.opponents.push(defender);
        s.positions.insert(defender, (8200, 3000));
        let runner = (8300, 5000);
        assert!(
            !offside_to(&s, (8000, 500), runner),
            "short of the line: misread"
        );
        assert!(
            offside_to(&s, (8200, 500), runner),
            "level with the line: read right"
        );
    }

    /// P1 (ADR-062 (b), `SIM_VERSION` 114): nearer to the line than his eye
    /// can tell apart at that distance, the runner looks level, so onside;
    /// a passer who saw exactly would call him off.
    #[test]
    fn a_runner_a_hair_past_the_line_looks_level() {
        let mut s = scene_with(Some(3400));
        let defender = PlayerId::new(101, 0);
        s.opponents.push(defender);
        s.positions.insert(defender, (8000, 3000));
        let from = (6000, 3000);
        let hair = (8010, 3000);
        assert!(offside_to(&s, from, hair), "the exact eye sees him off");
        s.level_share = 0.008;
        assert!(!offside_to(&s, from, hair), "10 cm at 20 m look level");
        assert!(offside_to(&s, from, (8100, 3000)), "1 m past is seen");
    }

    /// P1 (Law 11, `SIM_VERSION` 107): the passer sees the line. A teammate
    /// beyond the second-last opponent, nearer the goal than the ball, in
    /// their half, is offside; level with that opponent, or behind the
    /// ball, or in his own half, he is not.
    #[test]
    fn the_passer_sees_the_offside_line() {
        let mut s = scene_with(Some(3400));
        let defender = PlayerId::new(101, 0);
        s.opponents.push(defender);
        s.positions.insert(defender, (8000, 3000));
        let from = (6000, 3400);
        assert!(offside_to(&s, from, (8500, 3000)), "beyond the line");
        assert!(!offside_to(&s, from, (8000, 3600)), "level with him");
        assert!(!offside_to(&s, from, (5500, 3000)), "behind the ball");
        assert!(
            !offside_to(&s, (2000, 3400), (4000, 3000)),
            "in his own half"
        );
    }

    /// Twin (DD 2, ADR-040): the same man at the same spot and the same
    /// line; only the room where the ball lands changes.
    #[test]
    fn room_at_the_landing_grades_the_pass() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let geometric = |opp_x: i32| {
            let mut s = scene_with(None);
            let actor = s.actor;
            let mate = PlayerId::new(2, 0);
            let opp = PlayerId::new(101, 0);
            s.positions.insert(actor, (6000, 3400));
            s.teammates.push(mate);
            s.opponents.push(opp);
            s.positions.insert(mate, (7500, 3400));
            s.positions.insert(opp, (opp_x, 3400));
            let ops = vec![(opp_x, 3400)];
            let (cs, _) = pass_candidates(&s, (6000, 3400), &ops, 0.5, 0.5, &balance, false);
            cs.iter()
                .find(|c| matches!(c.kind, ChoiceKind::Pass(id) if id == mate))
                .expect("the pass to the free man exists")
                .geometric
        };
        assert!(
            geometric(10000) > geometric(9000),
            "more room at the same spot must be worth more"
        );
    }

    /// Twin (DD-81, LUNA): the same receiver at the same spot, only the
    /// marker 50 cm away instead of 25 m. The marked man is still a choice
    /// (a wall pass, a lay-off); the room only grades how good it looks.
    /// Before the fix the second scene had no ground-pass option at all.
    #[test]
    fn a_marked_mate_is_still_a_pass_option() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let worth = |opp_x: i32| {
            let mut s = scene_with(None);
            let actor = s.actor;
            let mate = PlayerId::new(2, 0);
            let opp = PlayerId::new(101, 0);
            s.positions.insert(actor, (6000, 3400));
            s.teammates.push(mate);
            s.opponents.push(opp);
            s.positions.insert(mate, (7500, 3400));
            s.positions.insert(opp, (opp_x, 3400));
            let ops = vec![(opp_x, 3400)];
            let (cs, _) = pass_candidates(&s, (6000, 3400), &ops, 0.5, 0.5, &balance, false);
            cs.iter()
                .find(|c| matches!(c.kind, ChoiceKind::Pass(id) if id == mate))
                .expect("a marked mate is still a ground-pass option")
                .geometric
        };
        let free = worth(10000);
        let marked = worth(7550);
        assert!(
            marked < free,
            "room grades the same pass: {marked} < {free}"
        );
    }

    /// Twin (DD?-88): the same pass, the same perceived line and the same
    /// onside runner; only whether the two line men are in sight now. The
    /// whistle still reads real positions (referee.rs), not this scene.
    #[test]
    fn an_unseen_offside_line_does_not_take_the_pass_away() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(None);
        let actor = s.actor;
        let mate = PlayerId::new(2, 0);
        let a = PlayerId::new(101, 0);
        let b = PlayerId::new(102, 0);
        s.positions.insert(actor, (6000, 3400));
        s.teammates.push(mate);
        s.opponents = vec![a, b];
        s.positions.insert(mate, (7900, 3400));
        s.positions.insert(a, (8000, 3000));
        s.positions.insert(b, (8000, 3800));
        let ops = vec![(8000, 3000), (8000, 3800)];
        let worth = |scene: &PerceivedScene| {
            pass_candidates(scene, (6000, 3400), &ops, 0.5, 0.5, &balance, false)
                .0
                .iter()
                .find(|c| matches!(c.kind, ChoiceKind::Pass(id) if id == mate))
                .expect("the pass to the free man exists")
                .geometric
        };
        let unseen = worth(&s);
        s.motion.insert(a, (0, 0));
        s.motion.insert(b, (0, 0));
        let seen = worth(&s);
        assert!(unseen > 0.0, "the remembered line keeps the pass: {unseen}");
        assert_eq!(
            seen, unseen,
            "the gaze this tick does not change the choice: {unseen} -> {seen}"
        );
    }

    fn shot_options(scene: &PerceivedScene) -> Vec<ChoiceCandidate> {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let (ctx, _) = build_choice(scene, Side::Right, 0.5, 0.04, &balance);
        ctx.candidates
            .into_iter()
            .filter(|c| matches!(c.kind, ChoiceKind::Shoot { .. }))
            .collect()
    }

    /// Twin (DD-47, ADR-057): two identical shooters but for the nerves they
    /// know they have. With a man on them the nervous one reads a wider miss
    /// and a worse chance, so he values the same shot less; with nobody
    /// near, pressure is zero and composure changes nothing.
    #[test]
    fn the_nervous_shooter_reads_his_own_shot_worse_under_pressure() {
        let best = |nerves: f64, pressured: bool| {
            let mut s = scene_with(Some(3400));
            s.own_nerves = nerves;
            if pressured {
                let man = PlayerId::new(104, 0);
                s.opponents.push(man);
                s.positions.insert(man, (9200, 3400));
            }
            shot_options(&s)
                .into_iter()
                .map(|c| c.geometric)
                .fold(f64::NEG_INFINITY, f64::max)
        };
        assert!(
            best(1.6, true) < best(0.4, true),
            "nerves must widen the miss he reads under pressure"
        );
        assert_eq!(
            best(1.6, false).total_cmp(&best(0.4, false)),
            std::cmp::Ordering::Equal,
            "without pressure his composure changes no shot"
        );
    }

    /// Twin test (ADR-031, the maintainer 2026-11-16: the foot is his
    /// choice). The same right-footer, the ball on his left foot on the
    /// left of the box: with space he moves it onto his right with a touch
    /// (the touch is worth more than the shot with the weak foot); with a
    /// man on him the touch is worth less than striking it now.
    #[test]
    fn with_space_he_moves_it_onto_his_strong_foot_under_pressure_he_strikes() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let (weak, strong) = (0.07, 0.02);
        let best = |defender: Option<(i32, i32)>| {
            let mut s = scene_with(Some(3400));
            s.positions.insert(PlayerId::new(1, 0), (9100, 4400));
            s.ball_foot = Some(Side::Left);
            s.shift = Some((strong, 90));
            if let Some(at) = defender {
                let d = PlayerId::new(104, 0);
                s.opponents.push(d);
                s.positions.insert(d, at);
            }
            let (ctx, _) = build_choice(&s, Side::Right, 0.5, weak, &balance);
            let worth = |shift: bool| {
                ctx.candidates
                    .iter()
                    .filter(|c| matches!(c.kind, ChoiceKind::Shift) == shift)
                    .filter(|c| matches!(c.kind, ChoiceKind::Shift | ChoiceKind::Shoot { .. }))
                    .map(|c| c.geometric)
                    .fold(f64::MIN, f64::max)
            };
            (worth(true), worth(false))
        };
        let (shift, now) = best(None);
        assert!(shift > now, "with space: touch {shift} now {now}");
        let (shift, now) = best(Some((9250, 4300)));
        assert!(shift < now, "under pressure: touch {shift} now {now}");
    }

    /// Twin test (ADR-052, he knows his own foot): two shooters identical
    /// but for the miss they expect of themselves; the poorer one aims
    /// nearer the middle, the better one nearer the post.
    #[test]
    fn the_poor_finisher_aims_nearer_the_middle() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let widest = |own_error: f64| {
            let (ctx, _) = build_choice(
                &scene_with(Some(3400)),
                Side::Right,
                0.5,
                own_error,
                &balance,
            );
            ctx.candidates
                .iter()
                .filter_map(|c| match c.kind {
                    ChoiceKind::Shoot {
                        aim_y,
                        contact_height,
                        ..
                    } if contact_height < 0.5 => Some((aim_y - 3400.0).abs()),
                    _ => None,
                })
                .fold(f64::MAX, f64::min)
        };
        let (good, poor) = (widest(0.005), widest(0.06));
        assert!(poor + 50.0 < good, "poor {poor} good {good}");
    }

    /// The through ball is an option (P1, plan L0-CLOSE 10a): a teammate
    /// he sees attacking the depth is offered the ball ahead of him, into
    /// the space he is running to, never behind.
    #[test]
    fn a_runner_is_offered_the_through_ball() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(Some(3400));
        let runner = PlayerId::new(2, 0);
        s.positions.insert(PlayerId::new(1, 0), (5000, 3400));
        s.teammates.push(runner);
        s.positions.insert(runner, (7000, 2500));
        s.runs.insert(runner, (8000, 2500));
        let (ctx, _) = build_choice(&s, Side::Right, 0.5, 0.04, &balance);
        let through = ctx.candidates.iter().find_map(|c| match c.kind {
            ChoiceKind::Through { to, at } if to == runner => Some(at),
            _ => None,
        });
        let at = through.expect("a through ball to the runner");
        assert!(at.0 >= 8000, "ahead of his run, not behind: {at:?}");
    }

    /// Twin (ADR-094, SIM 179): the same run, ball and scene; only the pace
    /// the passer believes of this mate changes. Knowing a fast runner he
    /// leads the pass further; thinking him slow he plays it shorter. The
    /// dito is identical, the luna decides where the ball goes.
    #[test]
    fn the_pace_he_believes_of_the_runner_moves_the_through_ball() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let runner = PlayerId::new(2, 0);
        let through_at = |believed: f64| {
            let mut s = scene_with(Some(3400));
            s.positions.insert(PlayerId::new(1, 0), (5000, 3400));
            s.teammates.push(runner);
            s.positions.insert(runner, (7000, 2500));
            s.runs.insert(runner, (8000, 2500));
            s.run_pace.insert(runner, believed);
            let (ctx, _) = build_choice(&s, Side::Right, 0.5, 0.04, &balance);
            ctx.candidates
                .iter()
                .find_map(|c| match c.kind {
                    ChoiceKind::Through { to, at } if to == runner => Some(at),
                    _ => None,
                })
                .expect("a through ball to the runner")
        };
        let (slow, fast) = (through_at(65.0), through_at(100.0));
        assert!(fast.0 > slow.0, "fast {fast:?} slow {slow:?}");
        assert!(slow.0 >= 8000, "both ahead of the run: {slow:?}");
    }

    /// The direction of the carry is his (P1, plan L0-CLOSE 10a): with a
    /// defender straight in front and room beside him, carrying it into
    /// the space on the side is worth more than carrying it into the man.
    #[test]
    fn he_carries_it_into_the_space_beside_the_man() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(None);
        let defender = PlayerId::new(105, 0);
        s.positions.insert(PlayerId::new(1, 0), (5000, 3400));
        s.opponents.push(defender);
        s.positions.insert(defender, (5600, 3400));
        let (ctx, _) = build_choice(&s, Side::Right, 0.5, 0.04, &balance);
        let straight = ctx
            .candidates
            .iter()
            .filter(|c| c.kind == ChoiceKind::Advance)
            .map(|c| c.geometric)
            .fold(0.0, f64::max);
        let aside = ctx
            .candidates
            .iter()
            .filter(|c| matches!(c.kind, ChoiceKind::Carry { .. }))
            .map(|c| c.geometric)
            .fold(0.0, f64::max);
        assert!(aside > straight, "aside {aside} straight {straight}");
    }

    /// Law 15: a throw-in is thrown to a mate, not kicked or carried. The
    /// same actor in the same scene still reads whom to throw to.
    #[test]
    fn a_throw_in_is_only_a_throw_to_a_mate() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(None);
        let mate = PlayerId::new(2, 0);
        s.teammates.push(mate);
        s.positions.insert(mate, (8000, 3000));
        let kinds = |scene: &PerceivedScene| {
            build_choice(scene, Side::Right, 0.5, 0.04, &balance)
                .0
                .candidates
                .into_iter()
                .map(|c| c.kind)
                .collect::<Vec<_>>()
        };
        let live = kinds(&s);
        assert!(
            live.iter().any(|k| matches!(k, ChoiceKind::Shoot { .. })),
            "with live ball he may shoot: {live:?}"
        );
        s.throw_in = true;
        let thrown = kinds(&s);
        assert!(
            thrown.iter().any(|k| matches!(
                k,
                ChoiceKind::Pass(_) | ChoiceKind::Loft(_) | ChoiceKind::Through { .. }
            )),
            "the taker still has a mate to throw to: {thrown:?}"
        );
        assert!(
            thrown.iter().all(|k| matches!(
                k,
                ChoiceKind::Pass(_) | ChoiceKind::Loft(_) | ChoiceKind::Through { .. }
            )),
            "a throw-in is only a throw to a mate: {thrown:?}"
        );
    }

    /// Twin test (Law 15): the same man with an opponent at his feet; only
    /// the ball is held for a throw-in. A foot pass carries the pressure of
    /// the kick; a throw leaves the hands without it, as `resolve_pass`
    /// applies it. Before, the actor widened his throw's miss with a
    /// pressure the engine never puts on it.
    #[test]
    fn a_throw_does_not_carry_the_kicks_pressure() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let rival = PlayerId::new(50, 0);
        let mut s = scene_with(None);
        s.positions.insert(rival, (1100, 3400));
        s.opponents.push(rival);
        let kicked = kick_pressure((1000, 3400), &s, &balance, 0);
        assert!(kicked > 0.0, "an opponent at his feet presses the kick");
        s.throw_in = true;
        assert_eq!(pass_error_pressure((1000, 3400), &s, &balance), 0.0);
    }

    /// A dead ball is played with the foot or thrown (Laws 8, 13-17): the
    /// taker still reads whom to pass to, but he cannot run with it, shield
    /// it or stop it. Same man, same scene, only the ball is dead.
    #[test]
    fn a_restart_taker_does_not_run_with_the_ball() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(None);
        let mate = PlayerId::new(2, 0);
        s.teammates.push(mate);
        s.positions.insert(mate, (8500, 3000));
        s.soon.insert(mate, (8400, 3000));
        s.shift = Some((0.0, 30));
        let kinds = |scene: &PerceivedScene| {
            build_choice(scene, Side::Right, 0.5, 0.04, &balance)
                .0
                .candidates
                .into_iter()
                .map(|c| c.kind)
                .collect::<Vec<_>>()
        };
        let running = |kinds: &[ChoiceKind]| {
            kinds.iter().any(|k| {
                matches!(
                    k,
                    ChoiceKind::Advance
                        | ChoiceKind::Carry { .. }
                        | ChoiceKind::Hold
                        | ChoiceKind::Shift
                )
            })
        };
        let live = kinds(&s);
        assert!(
            running(&live),
            "with a live ball he may run with it: {live:?}"
        );
        s.dead_ball = true;
        let restart = kinds(&s);
        assert!(
            !running(&restart),
            "a dead ball is kicked, not carried: {restart:?}"
        );
        assert!(
            restart.iter().any(|k| matches!(
                k,
                ChoiceKind::Pass(_) | ChoiceKind::Loft(_) | ChoiceKind::Through { .. }
            )),
            "he still chooses whom to play it to: {restart:?}"
        );
    }

    /// SIM 233 (the test of the puppet): same kicker, same scene, same
    /// clearance; only what he expects of his own pass changes.
    #[test]
    fn the_clearance_is_worth_what_this_kicker_expects_of_his_pass() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(None);
        let foe = PlayerId::new(105, 0);
        let mate = PlayerId::new(2, 0);
        s.positions.insert(PlayerId::new(1, 0), (500, 3400));
        s.opponents.push(foe);
        s.positions.insert(foe, (4600, 3000));
        s.teammates.push(mate);
        s.positions.insert(mate, (4500, 3000));
        let worth = |miss: f64| {
            let mut scene = s.clone();
            scene.reception.pass_miss_rad = miss;
            clear_candidate(&scene, (500, 3400), (0.5, 0.5), &balance)
                .expect("a clearance near his own goal")
                .geometric
        };
        assert!(
            worth(0.02) > worth(0.20),
            "the surer kicker expects more of the same clearance"
        );
    }

    /// SIM 233: a contest is decided by the same kicker's reckoned miss,
    /// not by a medium man's error. Only his pass miss changes here.
    #[test]
    fn the_contested_loft_is_worth_what_this_kicker_expects_of_his_pass() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(None);
        let mate = PlayerId::new(2, 0);
        let foe = PlayerId::new(105, 0);
        s.teammates.push(mate);
        s.positions.insert(mate, (2000, 3000));
        s.opponents.push(foe);
        s.positions.insert(foe, (2100, 3000));
        let worth = |miss: f64| {
            let mut scene = s.clone();
            scene.reception.pass_miss_rad = miss;
            build_choice(&scene, Side::Right, 0.5, 0.04, &balance)
                .0
                .candidates
                .into_iter()
                .find_map(|c| match c.kind {
                    ChoiceKind::Loft(p) if p == mate => Some(c.geometric),
                    _ => None,
                })
                .expect("a contested loft to the mate")
        };
        assert!(
            worth(0.02) > worth(0.20),
            "the surer kicker expects more of the same loft"
        );
    }

    /// Twin: the same kicker, the same receiver standing at the same spot,
    /// the same opponent on him; only the run the passer sees on the receiver
    /// changes. The engine plays a loft to where the man IS (the run is
    /// zeroed for a loft, `thought.rs`), so its error must not be weighed with
    /// the lead point of a ground pass. Before, a running man made the
    /// imagined loft drift more than the kick the engine would strike.
    #[test]
    fn a_loft_to_a_running_man_is_read_at_where_he_is() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mate = PlayerId::new(2, 0);
        let foe = PlayerId::new(105, 0);
        let worth = |motion: (i16, i16)| {
            let mut s = scene_with(None);
            s.positions.insert(s.actor, (5000, 3400));
            s.teammates.push(mate);
            s.positions.insert(mate, (8000, 3000));
            s.opponents.push(foe);
            s.positions.insert(foe, (8100, 3000));
            s.motion.insert(mate, motion);
            s.reception.pass_miss_rad = 0.10;
            build_choice(&s, Side::Right, 0.5, 0.04, &balance)
                .0
                .candidates
                .into_iter()
                .find_map(|c| match c.kind {
                    ChoiceKind::Loft(p) if p == mate => Some(c.geometric),
                    _ => None,
                })
                .expect("a contested loft to the mate")
        };
        let standing = worth((0, 0));
        let running = worth((0, 150));
        assert!(
            standing.is_finite() && running.is_finite(),
            "both lofts are options: {standing}, {running}"
        );
        assert_eq!(
            standing.total_cmp(&running),
            std::cmp::Ordering::Equal,
            "a loft goes where he is, not where a ground pass would lead him"
        );
    }

    /// SIM 237: a mate reaching the shot line opens it, an opponent at the
    /// same spot closes it. Before, filtering to opponents left no other
    /// side and any reachable man turned the shot to zero.
    #[test]
    fn a_mate_on_the_line_opens_the_shot_and_an_opponent_closes_it() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let contender = |mate: bool| ds_calculator::thought::Imagined {
            at: (10100, 3400),
            vel: (0.0, 0.0),
            accel: 0.0,
            reach: 0.0,
            speed: 30.0,
            reaction: 5.0,
            mate,
        };
        let open = shot_clear(
            (9000, 3400),
            (10500, 3400),
            &[contender(true)],
            balance.power_placed,
        );
        let closed = shot_clear(
            (9000, 3400),
            (10500, 3400),
            &[contender(false)],
            balance.power_placed,
        );
        assert!(
            open > closed,
            "the same spot: mate {open} must open more than opponent {closed}"
        );
    }

    /// Twin test (LUNA, DD-109): same shooter, goal, power and imagined
    /// defender; only his distance from the line changes. Both men can reach
    /// the line, but the one standing on it cuts the shot down more than the
    /// one who has to run to it. A reachable man grades the line; he does not
    /// turn the shot into zero, which is not a gate of perception (ADR-062)
    /// but the shooter weighing how open his own line is.
    #[test]
    fn a_distant_blocker_grades_the_shot_not_vetoes_it() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let contender = |y: i32| ds_calculator::thought::Imagined {
            at: (10000, y),
            vel: (0.0, 0.0),
            accel: 0.0,
            reach: 0.0,
            speed: 65.0,
            reaction: 3.0,
            mate: false,
        };
        let pos = (9000, 3400);
        let goal = (10500, 3400);
        let on_the_line = shot_clear(pos, goal, &[contender(3400)], balance.power_placed);
        let across_the_line = shot_clear(pos, goal, &[contender(3500)], balance.power_placed);
        assert!(
            on_the_line > 0.0 && across_the_line > on_the_line,
            "the same shot: on the line {on_the_line}, 1 m away {across_the_line}; \
             a reachable man grades the line, he does not zero the shot"
        );
    }

    /// SIM 234: the same defender, the same goal, two powers. The strong
    /// shot outruns him; the placed one gives him the interception. With
    /// the fixed 0.85 forecast both saw the same (clear) line.
    #[test]
    fn a_placed_shot_meets_the_blocker_the_strong_shot_outruns() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let blockers = [ds_calculator::thought::Imagined {
            at: (10100, 3400),
            vel: (0.0, 0.0),
            accel: 0.0,
            reach: 0.0,
            speed: 30.0,
            reaction: 5.0,
            mate: false,
        }];
        let strong = shot_clear((9000, 3400), (10500, 3400), &blockers, balance.power_strong);
        let placed = shot_clear((9000, 3400), (10500, 3400), &blockers, balance.power_placed);
        assert!(
            strong > placed,
            "the forecast must read the power of the strike: strong {strong}, placed {placed}"
        );
    }

    /// A penalty is a shot (Law 14): nobody is ahead of the ball, so the
    /// taker has no pass and no carry.
    #[test]
    fn a_penalty_is_only_a_shot() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let mut s = scene_with(Some(3400));
        s.positions.insert(PlayerId::new(1, 0), (9400, 3400));
        s.teammates.push(PlayerId::new(2, 0));
        s.positions.insert(PlayerId::new(2, 0), (9000, 3000));
        s.penalty_kick = true;
        let (ctx, _) = build_choice(&s, Side::Right, 0.5, 0.04, &balance);
        assert!(!ctx.candidates.is_empty());
        assert!(
            ctx.candidates
                .iter()
                .all(|c| matches!(c.kind, ChoiceKind::Shoot { .. }))
        );
    }

    /// Both posts are offered (P1, ADR-046 §1): before `SIM_VERSION` 60
    /// only the side of his foot existed, and he shot at the keeper.
    #[test]
    fn the_shooter_can_aim_at_either_post() {
        let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
        let (ctx, _) = build_choice(&scene_with(None), Side::Right, 0.5, 0.04, &balance);
        let aims: Vec<f64> = ctx
            .candidates
            .iter()
            .filter_map(|c| match c.kind {
                ChoiceKind::Shoot { aim_y, .. } => Some(aim_y),
                _ => None,
            })
            .collect();
        assert!(aims.iter().any(|y| *y > 3400.0) && aims.iter().any(|y| *y < 3400.0));
    }

    /// Twin test (SIM 182, DD-38): the same wide-angle shooter, only the
    /// keeper moves. Before, a keeper on the sight line made the shot
    /// invisible to the read filter, so an in-box striker passed instead of
    /// shooting. The keeper changes what the shot is worth (the chance of
    /// each post), not whether the goal is there to be seen.
    #[test]
    fn the_keeper_changes_the_shots_worth_not_his_sight_of_the_goal() {
        let mut covered = scene_with(Some(3400));
        covered.positions.insert(PlayerId::new(1, 0), (9999, 4336));
        let mut open = covered.clone();
        open.positions.insert(PlayerId::new(100, 0), (10500, 1000));

        let near = shot_options(&covered);
        let far = shot_options(&open);
        assert!(!near.is_empty() && near.len() == far.len());
        let cone = goal_cone((9999, 4336), (10500, 3400));
        assert!(cone > 0.3, "a goal 10 m away must be noticeable: {cone}");
        for (a, b) in near.iter().zip(&far) {
            assert!(
                (a.visibility - cone).abs() < 1e-9 && (a.visibility - b.visibility).abs() < 1e-9,
                "the keeper hid the sight of the goal: {:?} vs {:?}",
                a.visibility,
                b.visibility
            );
        }
        let best = |v: &[ChoiceCandidate]| {
            v.iter()
                .map(|c| c.geometric)
                .fold(f64::NEG_INFINITY, f64::max)
        };
        assert!(
            (best(&near) - best(&far)).abs() > 1e-6,
            "the keeper must still change the worth of the shot"
        );
    }

    #[cfg(test)]
    mod brings_tests {
        use super::*;

        /// The back pass (P1, plan L0-CLOSE 11, OI-98): missed, a ground
        /// pass whose line goes on into his own goal is a goal; played wide
        /// of the goal, or from too far for it to roll there, it is not.
        #[test]
        fn a_back_pass_that_runs_into_the_goal_is_seen_as_a_goal() {
            let goal = (0, 3400);
            assert!(runs_into_goal((2000, 3000), (600, 3300), goal, 1400.0));
            assert!(!runs_into_goal((2000, 1000), (600, 1200), goal, 1400.0));
            assert!(!runs_into_goal((6000, 3400), (3000, 3400), goal, 1400.0));
        }

        /// The clearance (P1, plan L0-CLOSE 11): pressed near his goal he
        /// kicks it where his side gets there first; with his teammate in
        /// the middle and their men on both wings, through the middle.
        #[test]
        fn the_clearance_goes_where_his_side_gets_there_first() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let mut s = scene((5000, 3400), Some((1100, 1500)));
            s.positions.insert(PlayerId::new(6, 0), (1000, 1500));
            for (i, y) in [(106u32, 680), (107, 6120)] {
                s.opponents.push(PlayerId::new(i, 0));
                s.positions.insert(PlayerId::new(i, 0), (5000, y));
            }
            let (ctx, _) = build_choice(&s, Side::Right, 0.5, 0.04, &b);
            let to = ctx.candidates.iter().find_map(|c| match c.kind {
                ChoiceKind::Clear { to } => Some(to),
                _ => None,
            });
            assert_eq!(to.map(|p| p.1), Some(3400), "{to:?}");
        }

        /// The clearance by the same measure (P1, `SIM_VERSION` 108, ADR-052
        /// §6): how pressed he is makes it an option near his goal, it does
        /// not add to what it is worth; before, it earned the danger of
        /// losing the ball where he stood, a bonus no other option had.
        #[test]
        fn the_clearance_earns_no_bonus_for_the_pressure() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let s = scene((5000, 3400), Some((1100, 1500)));
            let worth =
                |p: f64| clear_candidate(&s, (1000, 1500), (0.5, p), &b).map(|c| c.geometric);
            let (light, heavy) = (
                worth(0.2).expect("an option"),
                worth(0.9).expect("an option"),
            );
            assert!((light - heavy).abs() < 1e-12, "{light} {heavy}");
            assert_eq!(worth(0.0), None, "not pressed: no clearance");
        }

        /// P1 and twin (`SIM_VERSION` 125): pressed near his own goal with an
        /// opponent first to every landing up the pitch, he puts the ball
        /// into touch on his side; with his teammate free where it would come
        /// down, he clears it to him.
        #[test]
        fn pressed_with_nothing_on_he_puts_it_into_touch() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let from = (1000, 1500);
            let x = from.0 + mind().kick.clear_length_cm;
            let mut s = scene((9000, 6000), Some((1100, 1500)));
            for (k, y) in [680, 3400, 6120].into_iter().enumerate() {
                let o = PlayerId::new(110 + u32::try_from(k).expect("k"), 0);
                s.opponents.push(o);
                s.positions.insert(o, (x, y));
            }
            let to = |s: &PerceivedScene| match clear_candidate(s, from, (0.5, 0.9), &b) {
                Some(ChoiceCandidate {
                    kind: ChoiceKind::Clear { to },
                    ..
                }) => to,
                _ => (0, 3400),
            };
            assert!(to(&s).1 < 0, "into touch: {:?}", to(&s));
            let free = scene((x, 680), Some((1100, 1500)));
            assert!(to(&free).1 >= 0, "to his free teammate: {:?}", to(&free));
        }

        /// Twin (DD 5, closed by DD-8/DD-10): the same pressed defender,
        /// the same three men on every landing up the pitch, and now a mate
        /// waiting behind him. Under DD 5 that mate made the ball behind his
        /// own line the best landing; once the corner is read as the loss it
        /// is, a sure throw-in up the touchline is still better. The choice
        /// stays in `clear_candidate` (Law 17), it is simply never the least
        /// bad in this scene.
        #[test]
        fn a_corner_is_a_loss_even_with_a_mate_behind() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let from = (1000, 1500);
            let x = from.0 + mind().kick.clear_length_cm;
            let mut s = scene((500, 1500), Some((1100, 1500)));
            for (k, y) in [680, 3400, 6120].into_iter().enumerate() {
                let o = PlayerId::new(110 + u32::try_from(k).expect("k"), 0);
                s.opponents.push(o);
                s.positions.insert(o, (x, y));
            }
            let kind = clear_candidate(&s, from, (0.5, 0.9), &b)
                .expect("a clearance")
                .kind;
            assert!(
                matches!(kind, ChoiceKind::Clear { to } if to.1 < 0),
                "into touch, not into a corner: {kind:?}"
            );
        }

        /// Twin (DD-8): same defender, pressure and men. His mate is 15 m
        /// clear of the near landing, so a corner is no longer a free ball:
        /// he keeps it on the wing instead of knocking it behind his goal.
        #[test]
        fn a_corner_is_not_a_free_landing() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let from = (1000, 1500);
            let x = from.0 + mind().kick.clear_length_cm;
            let mut s = scene((500, 1500), None);
            let mate = PlayerId::new(8, 0);
            s.teammates.push(mate);
            s.positions.insert(mate, (x, 680));
            for (k, (ox, oy)) in [(x + 1500, 680), (x, 3400), (x, 6120)]
                .into_iter()
                .enumerate()
            {
                let o = PlayerId::new(110 + u32::try_from(k).expect("k"), 0);
                s.opponents.push(o);
                s.positions.insert(o, (ox, oy));
            }
            let kind = clear_candidate(&s, from, (0.5, 0.9), &b)
                .expect("a clearance")
                .kind;
            assert!(
                matches!(kind, ChoiceKind::Clear { to } if to == (x, 680)),
                "a contested corner is worse than the wing: {kind:?}"
            );
        }

        /// The pass into the run (P1, plan L0-CLOSE 11): standing, it goes
        /// where he is; running, ahead of him the way he runs, and farther
        /// ahead the longer the pass takes.
        #[test]
        fn a_pass_is_played_into_the_run() {
            let physics = (0.957, 60.0, 300.0);
            let at = (6000, 3400);
            assert_eq!(lead_point((5000, 3400), at, (0, 0), physics), at);
            let near = lead_point((5000, 3400), at, (0, 60), physics);
            let far = lead_point((2000, 3400), at, (0, 60), physics);
            assert!(near.1 > at.1 && near.0 == at.0, "{near:?}");
            assert!(far.1 > near.1, "{far:?} {near:?}");
        }

        /// A header in front of goal is read as an aimed shot (phase 2).
        #[test]
        fn a_header_in_front_of_goal_is_a_shot_choice() {
            let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let mut s = scene((3000, 3400), Some((9800, 3400)));
            s.keeper = Some(PlayerId::new(101, 0));
            s.positions.insert(PlayerId::new(101, 0), (10450, 3400));
            let h = header_shot(&s, (9800, 3400), 0.04, (0.5, 500), &balance);
            assert!(h.is_some(), "header in front of goal must be readable");
            let (aim_y, power, contact) = h.expect("some");
            assert!(power > 0.0 && power <= 1.0, "power {power}");
            assert!((0.0..=1.0).contains(&contact), "contact {contact}");
            assert!(aim_y > 3000.0 && aim_y < 3800.0, "aim {aim_y}");
        }

        /// Waiting for the moment (P1, plan L0-CLOSE 11, ADR-056): with his
        /// teammate coming up into free space, he weighs keeping the ball;
        /// the surer his body, the more it is worth under the same
        /// pressure, the less the poorer he reads the game; with nothing
        /// foreseen he does not weigh it.
        #[test]
        fn he_weighs_holding_the_ball_while_his_team_comes_up() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let hold = |s: &PerceivedScene| {
                let (ctx, _) = build_choice(s, Side::Right, 0.5, 0.04, &b);
                ctx.candidates
                    .iter()
                    .find(|c| c.kind == ChoiceKind::Hold)
                    .map(|c| c.geometric)
            };
            let mut s = scene((3000, 3400), Some((5200, 3400)));
            assert_eq!(hold(&s), None, "nothing imagined, nothing weighed");
            s.soon.insert(PlayerId::new(7, 0), (7500, 3400));
            s.shield_keep = 0.9;
            let strong = hold(&s).expect("a hold candidate");
            s.shield_keep = 0.2;
            let weak = hold(&s).expect("a hold candidate");
            assert!(strong > weak && weak > 0.0, "{strong} {weak}");
            // The poorer reader trusts less what he foresees.
            s.foresight = 0.3;
            let doubtful = hold(&s).expect("a hold candidate");
            assert!(doubtful < weak, "{doubtful} {weak}");
        }

        /// Twin (DD-6): the same man under the same pressure, the same
        /// foreseen scene — only nobody is going anywhere. Waiting for a
        /// moment that never comes is not a choice.
        #[test]
        fn he_does_not_wait_for_a_scene_that_does_not_change() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let has_hold = |s: &PerceivedScene| {
                let (ctx, _) = build_choice(s, Side::Right, 0.5, 0.04, &b);
                ctx.candidates.iter().any(|c| c.kind == ChoiceKind::Hold)
            };
            let mut s = scene((5200, 3400), Some((5500, 3400)));
            // What he sees coming is where the man already stands.
            s.soon.insert(PlayerId::new(7, 0), (5200, 3400));
            assert!(!has_hold(&s), "no new moment, nothing to wait for");
            s.soon.insert(PlayerId::new(7, 0), (7500, 3400));
            assert!(has_hold(&s), "the same man coming up gives the hold back");
        }

        /// Twin (DD-9): the same man, the same mate and the same opponent;
        /// only *who* moves changes. An opponent wandering off does not
        /// bring the pass nearer, so there is nothing to wait for. The
        /// mate coming up to the ball gives the hold back.
        #[test]
        fn the_wait_is_for_the_man_who_brings_the_option() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let has_hold = |s: &PerceivedScene| {
                let (ctx, _) = build_choice(s, Side::Right, 0.5, 0.04, &b);
                ctx.candidates.iter().any(|c| c.kind == ChoiceKind::Hold)
            };
            let mut s = scene((7000, 3400), Some((5500, 3400)));
            s.shield_keep = 0.9;
            s.soon.insert(PlayerId::new(105, 0), (5200, 3400));
            assert!(!has_hold(&s), "a man wandering off is not his option");
            s.soon.insert(PlayerId::new(7, 0), (7500, 3400));
            assert!(has_hold(&s), "his mate coming up is an option to await");
        }

        fn scene(mate: (i32, i32), opponent: Option<(i32, i32)>) -> PerceivedScene {
            let me = PlayerId::new(6, 0);
            let them = PlayerId::new(7, 0);
            let opp = PlayerId::new(105, 0);
            let mut positions = BTreeMap::new();
            positions.insert(me, (5000, 3400));
            positions.insert(them, mate);
            if let Some(o) = opponent {
                positions.insert(opp, o);
            }
            PerceivedScene {
                own_pace_cm_per_tick: 0.0,
                ball_foot: None,
                shift: None,
                actor: me,
                teammates: vec![me, them],
                opponents: opponent.map_or_else(Vec::new, |_| vec![opp]),
                positions,
                goal: (10500, 3400),
                own_goal: (0, 3400),
                ground_keep: 0.957,
                keeper: None,
                keeper_reach_cm: 0.0,
                can_carry: true,
                penalty_kick: false,
                throw_in: false,
                dead_ball: false,
                high_ball: false,
                runs: BTreeMap::new(),
                run_pace: BTreeMap::new(),
                horizon_cm: f64::MAX,
                strike_error_rad: 0.0,
                own_nerves: 1.0,
                soon: BTreeMap::new(),
                shield_keep: 0.0,
                foresight: 1.0,
                motion: BTreeMap::new(),
                level_share: 0.0,
                reception: ReceptionReckoning::default(),
            }
        }

        fn carry_salience_of(s: &PerceivedScene) -> f64 {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let (ctx, _) = build_choice(s, Side::Right, 0.5, 0.04, &b);
            ctx.candidates
                .iter()
                .filter(|c| c.kind == ChoiceKind::Advance)
                .map(|c| c.geometric)
                .fold(0.0, f64::max)
        }

        /// With room in front, carrying is an option of its own (P1,
        /// ADR-051); with an opponent two metres ahead it weighs less.
        /// Before `SIM_VERSION` 54 carrying was only the fallback.
        #[test]
        fn with_room_in_front_carrying_is_an_option() {
            let free = carry_salience_of(&scene((4000, 3400), None));
            let blocked = carry_salience_of(&scene((4000, 3400), Some((5200, 3400))));
            assert!(free > 0.0, "free: {free}");
            assert!(blocked < free / 2.0, "blocked {blocked}, free {free}");
        }

        /// SIM 238, finding #3: the misplaced loft is read with the
        /// pressure of the kick, not with the wider "how pressed I feel".
        /// An opponent ten metres away is outside the first but inside the
        /// second: the two readings must differ.
        #[test]
        fn a_ten_metre_opponent_pressures_the_kick_but_not_the_mood() {
            let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let s = scene((4000, 3400), Some((6000, 3400)));
            let felt = pressure_on((5000, 3400), &s, &balance);
            let kick = kick_pressure((5000, 3400), &s, &balance, 0);
            assert!(felt <= 0.0, "felt: {felt}");
            assert!(kick > 0.0, "kick: {kick}");
        }

        /// DD-116: the same scene and the same opponent, only the carrier's
        /// own pace changes. The fast man sees more room and values carrying
        /// more; the old generic pace gave both the same reading.
        #[test]
        fn the_carrier_sees_the_room_his_own_legs_cover() {
            let balance = ds_calculator::shot_choice::ShotChoiceBalance::load();
            // Ahead and to one side, so that the race is to the end of his
            // carry (DD-137: with the man standing on that end, both paces
            // lost it, and only the old constant pace left the fast man a
            // few hundredths).
            let opponents = [(6500, 4400)];
            let salience = |pace| {
                carry_salience(
                    (5000, 3400),
                    ((10500, 3400), (0, 3400)),
                    (1.0, 0.0),
                    &opponents,
                    0.5,
                    pace,
                    &balance,
                )
                .0
            };
            let slow = salience(40.0);
            let fast = salience(80.0);
            assert!(fast > slow, "slow {slow}, fast {fast}");
        }

        fn pass_salience(s: &PerceivedScene, appetite: f64) -> f64 {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let (ctx, _) = build_choice(s, Side::Right, appetite, 0.04, &b);
            ctx.candidates
                .iter()
                .find(|c| matches!(c.kind, ChoiceKind::Pass(_)))
                .map_or(0.0, |c| c.geometric)
        }

        /// Twin test (OI-116, ADR-101): the first pass is the same in both
        /// scenes — same carrier, same receiver, same landing point, and a
        /// marker far from all of it. Only the pass the receiver will have
        /// changes: his own mate free, or the same mate marked. The passer
        /// reads one more step; nothing is imposed on the receiver.
        #[test]
        fn a_pass_to_a_man_with_a_free_pass_is_worth_more() {
            let mate = PlayerId::new(8, 0);
            let marker = PlayerId::new(106, 0);
            let deep_a = PlayerId::new(107, 0);
            let deep_b = PlayerId::new(108, 0);
            // Two men shallow and wide keep the receiver onside in both
            // scenes, far from the ball's path and from his next pass.
            let mut free = scene((7000, 3400), None);
            free.opponents.extend([deep_a, deep_b]);
            free.positions.insert(deep_a, (9000, 3400));
            free.positions.insert(deep_b, (9200, 3400));
            // He has looked at both men of the line: this test is about
            // the receiver's next pass, not about the glance (DD 3).
            free.motion.insert(deep_a, (0, 0));
            free.motion.insert(deep_b, (0, 0));
            free.teammates.push(mate);
            free.positions.insert(mate, (8500, 4800));

            // Only the marker near the mate's next landing point changes.
            let mut guarded = free.clone();
            guarded.opponents.push(marker);
            guarded.positions.insert(marker, (8560, 4800));

            let wide = pass_salience(&free, 0.5);
            let closed = pass_salience(&guarded, 0.5);
            assert!(wide > closed, "free next pass {wide}, marked {closed}");
        }

        fn loft_salience(s: &PerceivedScene) -> f64 {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let (ctx, _) = build_choice(s, Side::Right, 0.5, 0.04, &b);
            let loft = ctx
                .candidates
                .iter()
                .find(|c| matches!(c.kind, ChoiceKind::Loft(_)))
                .expect("a contested loft is still an option");
            loft.geometric
        }

        /// Twin test (OI-102, SIM 149; DD-86): the same long ball to the same
        /// target man with a defender at his shoulder; only what the passer
        /// believes of his man in the air changes. Stronger, even, weaker —
        /// all three are options, graded in that order. Before SIM 149 the
        /// ball was worth nothing either way; before DD-86 the even and the
        /// weaker case had no confidence at all.
        #[test]
        fn the_long_ball_to_the_man_who_wins_it_in_the_air() {
            let mate = PlayerId::new(7, 0);
            let opp = PlayerId::new(105, 0);
            let mut s = scene((8000, 3400), Some((8060, 3450)));
            s.reception.aerial.insert(opp, 0.5);
            s.reception.aerial.insert(mate, 0.9);
            let strong = loft_salience(&s);
            s.reception.aerial.insert(mate, 0.5);
            let even = loft_salience(&s);
            s.reception.aerial.insert(mate, 0.2);
            let weak = loft_salience(&s);
            assert!(strong > 0.0, "strong {strong}");
            assert!(
                even > weak,
                "an even header grades above a weak one: {even} > {weak}"
            );
            assert!(weak < strong, "weak {weak}, strong {strong}");
        }

        fn loft_salience_to(s: &PerceivedScene, target: PlayerId) -> f64 {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let (ctx, _) = build_choice(s, Side::Right, 0.5, 0.04, &b);
            ctx.candidates
                .iter()
                .find(|c| matches!(c.kind, ChoiceKind::Loft(id) if id == target))
                .map_or(0.0, |c| c.geometric)
        }

        /// Twin test (ADR-101 §Conseguenze; SIM 210 reverted by SIM 213;
        /// kept for the contested ball by DD-133): the same long ball to the
        /// same target man, a defender at his shoulder, and only the pass
        /// that man will have where it comes down changes — his next mate
        /// free, or that mate marked. A ball won in the air is a header or a
        /// knock-down, not a ball at his feet: the loft reads the landing.
        #[test]
        fn a_long_ball_does_not_read_past_the_landing() {
            let target = PlayerId::new(7, 0);
            let next = PlayerId::new(8, 0);
            let cover = PlayerId::new(105, 0);
            let marker = PlayerId::new(106, 0);
            // The defender at the target man's shoulder, the same in both.
            let mut open = scene((8000, 3400), Some((8000, 3700)));
            open.reception.aerial.insert(target, 0.9);
            open.reception.aerial.insert(cover, 0.4);
            open.motion.insert(cover, (0, 0));
            open.teammates.push(next);
            open.positions.insert(next, (9000, 4400));
            // Only the man on the next landing point changes.
            let mut closed = open.clone();
            closed.opponents.push(marker);
            closed.positions.insert(marker, (9060, 4400));
            closed.motion.insert(marker, (0, 0));
            let free = loft_salience_to(&open, target);
            let guarded = loft_salience_to(&closed, target);
            assert!(free > 0.0, "the loft stays an option");
            assert_eq!(
                free, guarded,
                "the loft reads the landing, not the next pass"
            );
        }

        /// Twin test (DD-133, ADR-101 amendment, SIM 259): the same long
        /// ball to the same target man, nobody near where it comes down, the
        /// same opponents (so the same lines), and only the pass that man
        /// will have changes — a mate free ahead of him, or nobody there. He
        /// controls it at his feet, so the ball in the air is worth his next
        /// pass as the ball on the ground is. Before, the two were equal
        /// (SIM 213: the loft read only its landing).
        #[test]
        fn a_long_ball_he_controls_is_worth_his_next_pass() {
            let target = PlayerId::new(7, 0);
            let next = PlayerId::new(8, 0);
            // The only defender far from the landing, the same in both.
            let mut alone = scene((8000, 3400), Some((3000, 6000)));
            alone.motion.insert(PlayerId::new(105, 0), (0, 0));
            let mut with_mate = alone.clone();
            with_mate.teammates.push(next);
            with_mate.positions.insert(next, (9000, 4400));
            let free = loft_salience_to(&with_mate, target);
            let nothing = loft_salience_to(&alone, target);
            assert!(
                free > nothing,
                "a free next mate makes the long ball worth more: {free} vs {nothing}"
            );
        }

        /// ADR-050 (P1): a pass forward is more salient than the same pass back,
        /// and a pass back is still an option.
        #[test]
        fn a_pass_forward_brings_more_than_a_pass_back() {
            let forward = pass_salience(&scene((6500, 3400), None), 0.8);
            let back = pass_salience(&scene((3500, 3400), None), 0.8);
            assert!(forward > back, "{forward} vs {back}");
            assert!(back > 0.0, "a pass back stays an option");
        }

        /// ADR-050: under pressure the carrier weighs going forward less.
        #[test]
        fn under_pressure_progression_counts_less() {
            let free = pass_salience(&scene((6500, 3400), None), 0.8);
            let pressed = pass_salience(&scene((6500, 3400), Some((5100, 3400))), 0.8);
            assert!(free > pressed, "{free} vs {pressed}");
        }

        /// Twin (DD-91(d)): the same carrier, mate and opponent; only the
        /// room in front changes. With room he carries; with a man two metres
        /// ahead he circulates. Both remain options in both scenes: the read
        /// grades them, it does not take them away (LUNA).
        #[test]
        fn when_space_ahead_closes_the_carrier_circulates() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let context = |ahead| {
                let s = scene((6200, 3400), Some(ahead));
                build_choice(&s, Side::Right, 0.5, 0.04, &b).0
            };
            let chosen = |ahead| {
                let mut g = crate::GroundTruth::new(42, ds_core::ids::MatchId::new(1, 0));
                let ctx = context(ahead);
                g.resolve_choice(&ctx).chosen
            };
            let open = chosen((9500, 5000));
            let closed = chosen((5200, 3400));
            assert!(
                matches!(open, ChoiceKind::Advance | ChoiceKind::Carry { .. }),
                "with room he carries: {open:?}"
            );
            assert!(matches!(closed, ChoiceKind::Pass(_)), "closed: {closed:?}");
            for ahead in [(9500, 5000), (5200, 3400)] {
                let ctx = context(ahead);
                assert!(
                    ctx.candidates
                        .iter()
                        .any(|c| matches!(c.kind, ChoiceKind::Pass(_)) && c.geometric > 0.0),
                    "the circulation stays an option at {ahead:?}"
                );
                assert!(
                    ctx.candidates.iter().any(|c| matches!(
                        c.kind,
                        ChoiceKind::Advance | ChoiceKind::Carry { .. }
                    ) && c.geometric > 0.0),
                    "the carry stays an option at {ahead:?}"
                );
            }
        }

        /// ADR-050: the shot does not vanish at 25 m.
        #[test]
        fn a_shot_from_thirty_metres_is_still_an_option() {
            let b = ds_calculator::shot_choice::ShotChoiceBalance::load();
            let mut s = scene((0, 0), None);
            s.positions.insert(s.actor, (10500 - 3000, 3400));
            let (ctx, _) = build_choice(&s, Side::Right, 0.5, 0.04, &b);
            assert!(
                ctx.candidates
                    .iter()
                    .any(|c| matches!(c.kind, ChoiceKind::Shoot { .. }) && c.geometric > 0.0)
            );
        }
    }
}
