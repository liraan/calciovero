//! The actor: the decision belongs to the player, not to the engine.
//!
//! ADR-043, IDEA-DESIGN-013: the engine provides the observable facts;
//! the actor reads them and decides. `Actor::decide` is the door.
//!
//! **The scene is perceived facts, not options (ADR-039 step 1).** The
//! engine provides the observable facts (who is where, the goal, the
//! possession, the latencies); the actor reads them with his
//! characteristics and produces the choice. A scene that already carried
//! the evaluated options would be the engine deciding what the actor sees
//! as an option: the defect `MatchState::decide` has, one level up.
//!
//! **Plane B by construction (D2).** The scene the actor receives carries
//! positions, the goal, the possession and the latencies: no latent
//! enters it. The actor asks the custodian (Plane A) only through
//! `resolve_choice`, whose door is `ds_orchestrator::choice`.
//!
//! **What is not here yet:** the read (`build_choice`) still lives in
//! `ds-match`. Moving it here is the second step (A.1-bis), and it is
//! the step that changes behaviour (the read becomes the actor's). This
//! commit is the door: `Actor::decide` calls `resolve_choice` on a
//! `ChoiceContext` the engine built. The form is (b) of the 2026-11-10
//! session; the intermediate (a) was rejected by the filters.

use crate::GroundTruth;
use ds_calculator::Custodian;
use ds_core::ids::PlayerId;

/// The actor: a player, and the decision he makes.
///
/// `Actor` is a type, not a `PlayerId` passed as a parameter: that is the
/// property the engine never had (ADR-043 §Luna), and the reason three
/// decisions (carrier, `freedom_cm`, `Custodian`) were blocked.
#[derive(Debug, Clone, Copy)]
pub struct Actor {
    player: PlayerId,
}

impl Actor {
    /// Builds an actor from a player id.
    #[must_use]
    pub const fn new(player: PlayerId) -> Self {
        Self { player }
    }

    /// The player this actor is.
    #[must_use]
    pub const fn player(&self) -> PlayerId {
        self.player
    }

    /// Decides, from the scene the actor perceives (ADR-043, ADR-047).
    ///
    /// The read is the actor's: he derives his preferred foot from the
    /// custodian (a fact of the body, Plane B by the time the read sees
    /// it), builds the complete phrases from the scene, and chooses.
    /// The engine applies the outcome; it does not choose.
    ///
    /// Returns the chosen kind and the freedoms of the pass receivers,
    /// so the engine can carry them to `resolve_pass` after the choice.
    pub fn decide(
        &self,
        scene: &crate::read::PerceivedScene,
        hidden: &mut GroundTruth,
        tick: u64,
    ) -> (crate::ChoiceKind, std::collections::BTreeMap<PlayerId, i64>) {
        let (chosen, _, freedoms) = self.decide_with_context(scene, hidden, tick);
        (chosen, freedoms)
    }

    /// Like `decide`, but also returns the `ChoiceContext` with all
    /// candidates (for trace diagnostic, ADR-123).
    pub fn decide_with_context(
        &self,
        scene: &crate::read::PerceivedScene,
        hidden: &mut GroundTruth,
        tick: u64,
    ) -> (
        crate::ChoiceKind,
        crate::ChoiceContext,
        std::collections::BTreeMap<PlayerId, i64>,
    ) {
        let _ = tick;
        let (scene, preferred_foot, risk_appetite, own_error) = self.own_scene(scene, hidden);
        let balance = hidden.shot_choice_balance();
        let (ctx, freedoms) =
            crate::read::build_choice(&scene, preferred_foot, risk_appetite, own_error, balance);
        let outcome = hidden.resolve_choice(&ctx);
        (outcome.chosen, ctx, freedoms)
    }

    /// The scene as this player reads it, with what he knows of himself
    /// and of his teammates (ADR-052): his game reading, his better foot,
    /// his appetite for risk, his own miss, his teammates' touch and worth
    /// in the air. The same head for every choice he makes (code audit A8:
    /// the choice at the reception was made with none of it).
    #[allow(clippy::trivially_copy_pass_by_ref)] // as the other methods of Actor
    fn own_scene(
        &self,
        scene: &crate::read::PerceivedScene,
        hidden: &mut GroundTruth,
    ) -> (crate::read::PerceivedScene, crate::Side, f64, f64) {
        // How far he trusts what he imagines the others will do (ADR-052):
        // his own game reading, read here by the actor (ADR-112; before, the
        // engine put it in the scene).
        let mut own = scene.clone();
        own.foresight = hidden
            .custodian(self.player)
            .value(ds_calculator::Characteristic::GameReading);
        // How far ahead he sees and how much pressure shakes him, read by
        // himself too (code audit S7: the engine read them and put them in
        // the scene).
        own.horizon_cm = hidden.horizon_cm(self.player);
        own.own_nerves = hidden.kicker_nerves(self.player);
        let scene = &own;
        let preferred_foot = {
            let mut custodian = hidden.custodian(self.player);
            let left = custodian.value(ds_calculator::Characteristic::LeftFoot);
            let right = custodian.value(ds_calculator::Characteristic::RightFoot);
            if left > right {
                crate::Side::Left
            } else {
                crate::Side::Right
            }
        };
        // His appetite for risk: how much he weighs going forward (ADR-050).
        let risk_appetite = hidden
            .custodian(self.player)
            .value(ds_calculator::Characteristic::RiskManagement);
        // His own miss, as well as he reads it (ADR-052; plan L0-CLOSE 11,
        // as for the other causes of his strike since `SIM_VERSION` 88):
        // the base of the kick's error angle for his finishing and his
        // better foot, which a poor reader of the game underrates.
        // With the foot the ball is on (ADR-031); in front of him, the
        // better one. If it is on the weaker foot he also reckons the
        // better one, for the touch that would move it there.
        let (own_error, strong_error) = {
            let mut custodian = hidden.custodian(self.player);
            let reading = custodian.value(ds_calculator::Characteristic::GameReading);
            let finishing = custodian.value(ds_calculator::Characteristic::Finishing);
            let left = custodian.value(ds_calculator::Characteristic::LeftFoot);
            let right = custodian.value(ds_calculator::Characteristic::RightFoot);
            let now = match scene.ball_foot {
                Some(crate::Side::Left) => left,
                Some(crate::Side::Right) => right,
                None => left.max(right),
            };
            let k = hidden.kick_balance();
            (
                k.miss_reckoned(finishing, now, reading),
                k.miss_reckoned(finishing, left.max(right), reading),
            )
        };
        // His own pass's miss, as for his shot (SIM 194). A throw-in is
        // played with the hands, not the foot (Law 15): `resolve_pass` grades
        // every thrown ball by goalkeeping, so the thrower must reckon that
        // same miss, not the one his passing foot makes.
        let pass_miss = if scene.throw_in {
            own_throw_miss(hidden, self.player)
        } else {
            own_pass_miss(hidden, self.player, scene.ball_foot)
        };
        // What he reckons of his teammates' reception (ADR-058): their
        // first touch, which he knows from playing with them, and the
        // difficulty, as well as he reads the game.
        let mut scene = scene.clone();
        if scene.ball_foot.is_some_and(|f| f != preferred_foot) {
            if let Some((_, closing)) = scene.shift {
                scene.shift = Some((strong_error, closing));
            }
        } else {
            scene.shift = None;
        }
        scene.reception.pass_miss_rad = pass_miss;
        scene.reception.reading = hidden
            .custodian(self.player)
            .value(ds_calculator::Characteristic::GameReading);
        scene.reception.speed_ref = hidden.kick_balance().speed_ref_cm_per_tick;
        let duel = hidden.duel_balance();
        #[allow(clippy::cast_precision_loss)] // cm on a pitch: far below 2^52
        let reach_cm = duel.slide_reach_cm() as f64;
        scene.reception.reach_cm = reach_cm;
        // What he knows of a teammate is what he has seen of him (the
        // three planes of every actor, foundations §3): a mate he knows
        // well and a good reader of the game see him nearly as he is; a
        // stranger, or a poor reader, as an average man. The same trust
        // as the runner's pace (SIM 179): intesa times game reading.
        // How far he believes each mate reaches a ball passing him (SIM 194).
        let reaches = believed_reaches(hidden, &scene);
        scene.reception.ball_reach.extend(reaches);
        let reading = scene.reception.reading;
        let trust = |id: &PlayerId| {
            let t = scene.reception.intesa.get(id).copied().unwrap_or(0.0);
            t.clamp(0.0, 1.0) * reading
        };
        // His next pass is believed with his technique and composure (SIM 244).
        for (id, miss, nerves) in believed_mate_kicks(hidden, &scene) {
            scene.reception.pass_miss_by_mate.insert(id, miss);
            scene.reception.pass_nerves_by_mate.insert(id, nerves);
        }
        for id in &scene.teammates {
            let touch = believed_of_mate(trust(id), hidden.latents_for(*id).technical.first_touch);
            scene.reception.first_touch.insert(*id, touch);
        }
        // What he believes each man is worth in the air (OI-102, SIM 149):
        // a teammate he knows; an opponent he sees the size of, the rest
        // as an average man.
        for id in scene.teammates.iter().chain(scene.opponents.iter()) {
            let Some(height) = scene.reception.heights.get(id).copied() else {
                continue;
            };
            let force = if scene.teammates.contains(id) {
                let l = hidden.latents_for(*id);
                let t = trust(id);
                #[allow(clippy::cast_possible_truncation)] // a belief in [0, 1]
                let b = |v: f32| believed_of_mate(t, v) as f32;
                duel.aerial_force(
                    b(l.technical.heading),
                    b(l.physical.explosive_force),
                    b(l.physical.maximal_force),
                    height,
                )
            } else {
                duel.aerial_force(0.5, 0.5, 0.5, height)
            };
            scene.reception.aerial.insert(*id, f64::from(force));
        }
        (scene, preferred_foot, risk_appetite, own_error)
    }

    /// The choice at the reception (ADR-064): before his touch, from the
    /// scene he will have with the ball where it reaches him, he weighs
    /// controlling it against clearing it first time. Controlling is worth
    /// his best option afterwards if his touch masters the ball
    /// (`controls`, ADR-058: he knows his touch, he sees its speed and the
    /// man on him), else the ball lost where he stands; the clearance is
    /// worth what its landing is worth, as for the carrier (ADR-052). The
    /// first-time pass and shot are the next step of ADR-064. Returns the
    /// clearance's landing if he clears.
    ///
    /// Controlled, he keeps it to his decision only as far as the man on
    /// him lets him: `kept` is how sure he is that he plays it before he
    /// is challenged, or that his body holds the challenge (the man's run
    /// at the pace he believes against his own time to decide, and his
    /// shield, the quantities of `hold_candidate`).
    pub fn first_time(
        &self,
        scene: &crate::read::PerceivedScene,
        hidden: &mut GroundTruth,
        (controls, kept): (bool, f64),
    ) -> Option<(i32, i32)> {
        // The same head as in `decide` (SIM 197, code audit A8): his own
        // miss, his better foot, his teammates' touch as he knows them.
        // Before, a perfect strike off the right foot, and every teammate's
        // touch sure.
        let (scene, preferred_foot, risk_appetite, own_error) = self.own_scene(scene, hidden);
        let scene = &scene;
        let at = scene.positions.get(&self.player).copied()?;
        let balance = hidden.shot_choice_balance();
        let (ctx, _) =
            crate::read::build_choice(scene, preferred_foot, risk_appetite, own_error, balance);
        let clear = ctx.candidates.iter().find_map(|c| match c.kind {
            crate::ChoiceKind::Clear { to } => Some((c.geometric, to)),
            _ => None,
        })?;
        let loss = crate::read::space_value(at, scene.own_goal, scene.goal);
        let lost_here =
            ds_calculator::thought::ThoughtBalance::expected(0.0, 0.0, loss, risk_appetite);
        let control = if controls {
            let best = ctx
                .candidates
                .iter()
                .filter(|c| !matches!(c.kind, crate::ChoiceKind::Clear { .. }))
                .map(|c| c.geometric)
                .fold(f64::NEG_INFINITY, f64::max);
            let kept = kept.clamp(0.0, 1.0);
            kept.mul_add(best, (1.0 - kept) * lost_here)
        } else {
            lost_here
        };
        (clear.0 > control).then_some(clear.1)
    }
}

/// The base of his own pass's miss as he reckons it, radians (SIM 194, as
/// for his shot): his passing and the foot the ball is on (in front of him,
/// the better one), as well as he reads the game.
fn own_pass_miss(hidden: &mut GroundTruth, player: PlayerId, foot: Option<crate::Side>) -> f64 {
    let mut custodian = hidden.custodian(player);
    let reading = custodian.value(ds_calculator::Characteristic::GameReading);
    let left = custodian.value(ds_calculator::Characteristic::LeftFoot);
    let right = custodian.value(ds_calculator::Characteristic::RightFoot);
    let passing = f64::from(hidden.latents_for(player).technical.passing);
    let now = match foot {
        Some(crate::Side::Left) => left,
        Some(crate::Side::Right) => right,
        None => left.max(right),
    };
    hidden.kick_balance().miss_reckoned(passing, now, reading)
}

/// The base of his own throw's miss as he reckons it, radians: the hands'
/// precision the engine applies to every thrown ball (`resolve_pass`), with
/// no foot and no pressure on the hands, as well as he reads the game.
fn own_throw_miss(hidden: &mut GroundTruth, player: PlayerId) -> f64 {
    let mut custodian = hidden.custodian(player);
    let reading = custodian.value(ds_calculator::Characteristic::GameReading);
    let hands = f64::from(hidden.latents_for(player).technical.goalkeeping);
    hidden.kick_balance().miss_reckoned(hands, 1.0, reading)
}

/// What the actor believes of each mate's next kick (OI-116, SIM 190,
/// SIM 244): his miss in radians and how much pressure disturbs him. The
/// mate is another man. A mate he knows and a good reader of the game show
/// him nearly the kick he makes; a stranger, or a poor reader, an average
/// man. The same trust that grades his touch and reach.
fn believed_mate_kicks(
    hidden: &mut GroundTruth,
    scene: &crate::read::PerceivedScene,
) -> Vec<(PlayerId, f64, f64)> {
    let k = hidden.kick_balance();
    let reading = scene.reception.reading;
    scene
        .teammates
        .iter()
        .map(|id| {
            let trust = scene
                .reception
                .intesa
                .get(id)
                .copied()
                .unwrap_or(0.0)
                .clamp(0.0, 1.0)
                * reading;
            let believed = |v: f32| believed_of_mate(trust, v);
            let l = hidden.latents_for(*id).technical;
            (
                *id,
                k.miss_reckoned(
                    believed(l.passing),
                    believed(l.left_foot.max(l.right_foot)),
                    reading,
                ),
                hidden.believed_kicker_nerves(*id, trust),
            )
        })
        .collect()
}

/// How far from his feet he believes each teammate reaches a ball passing
/// him, cm (SIM 194): the control radius by the reactivity he believes of
/// him, trusted as far as their intesa and his reading go (SIM 190).
fn believed_reaches(
    hidden: &mut GroundTruth,
    scene: &crate::read::PerceivedScene,
) -> Vec<(PlayerId, f64)> {
    if scene.reception.control_radius_cm <= 0.0 {
        return Vec::new();
    }
    #[allow(clippy::cast_possible_truncation)] // cm
    let radius = scene.reception.control_radius_cm.round() as i32;
    scene
        .teammates
        .iter()
        .map(|id| {
            let trust = scene
                .reception
                .intesa
                .get(id)
                .copied()
                .unwrap_or(0.0)
                .clamp(0.0, 1.0)
                * scene.reception.reading;
            #[allow(clippy::cast_possible_truncation)] // a belief in [0, 1]
            let reactivity =
                believed_of_mate(trust, hidden.latents_for(*id).physical.reactivity) as f32;
            #[allow(clippy::cast_precision_loss)] // cm
            let reach = hidden.offball_balance().ball_reach_cm(radius, reactivity) as f64;
            (*id, reach)
        })
        .collect()
}

/// What a player believes of a teammate's latent (SIM 190): the truth as
/// far as he trusts what he has seen of him (`trust`: their intesa times
/// his game reading, the same trust as the runner's pace, SIM 179), the
/// rest an average man (0.5, as he sees every opponent). No number of its
/// own: the scale's middle and the two characteristics already there.
#[must_use]
pub fn believed_of_mate(trust: f64, truth: f32) -> f64 {
    trust.clamp(0.0, 1.0).mul_add(f64::from(truth) - 0.5, 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twin test (SIM 190): the same mate with a fine first touch; only
    /// how far the passer trusts what he knows of him changes. A stranger,
    /// or a passer who cannot read the game, sees an average man; a mate
    /// he knows, read well, he sees as he is; between them, in order.
    #[test]
    fn a_mate_is_known_as_far_as_he_is_trusted() {
        let fine = 0.9_f32;
        assert!((believed_of_mate(0.0, fine) - 0.5).abs() < 1e-12);
        assert!((believed_of_mate(1.0, fine) - f64::from(fine)).abs() < 1e-6);
        let some = believed_of_mate(0.25, fine);
        assert!(some > 0.5 && some < f64::from(fine), "some {some}");
        // The same for a poor touch: trusted less, he is thought better.
        let poor = 0.1_f32;
        assert!(believed_of_mate(0.25, poor) > f64::from(poor));
    }

    #[test]
    fn actor_is_a_player() {
        let a = Actor::new(PlayerId::new(7, 0));
        assert_eq!(a.player(), PlayerId::new(7, 0));
    }

    /// Twin test (Law 15): the same man, the same body, the same scene; only
    /// the ball is held for a throw-in. The engine throws with his hands and
    /// grades the throw by goalkeeping, so the thrower must reckon that miss
    /// and not the one his passing foot makes. Before, both reads were the
    /// foot's and a thrower with good hands and poor feet misjudged his throw.
    #[test]
    fn a_throw_is_reckoned_with_the_hands_not_the_passing_foot() {
        use ds_core::ids::MatchId;
        use std::collections::BTreeMap;
        let mut g = GroundTruth::new(42, MatchId::new(1, 0));
        let me = (0..=200_u32)
            .map(|slot| PlayerId::new(slot, 0))
            .find(|&p| {
                (g.characteristic(p, "goalkeeping").unwrap()
                    - g.characteristic(p, "passing").unwrap())
                .abs()
                    > 0.05
            })
            .expect("a man whose hands differ from his passing foot");
        let scene = |throw_in| crate::read::PerceivedScene {
            own_pace_cm_per_tick: 0.0,
            ball_foot: Some(crate::Side::Right),
            shift: None,
            actor: me,
            teammates: vec![me],
            opponents: vec![],
            positions: BTreeMap::from([(me, (1000, 3400))]),
            goal: (10500, 3400),
            own_goal: (0, 3400),
            ground_keep: 0.957,
            keeper: None,
            keeper_reach_cm: 0.0,
            can_carry: false,
            penalty_kick: false,
            throw_in,
            dead_ball: throw_in,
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
            reception: crate::read::ReceptionReckoning::default(),
        };
        let reading = g.characteristic(me, "game_reading").unwrap();
        let foot = g.characteristic(me, "right_foot").unwrap();
        let hands = g.characteristic(me, "goalkeeping").unwrap();
        let passing = g.characteristic(me, "passing").unwrap();
        let k = g.kick_balance();
        let thrown = Actor::new(me).own_scene(&scene(true), &mut g).0;
        let kicked = Actor::new(me).own_scene(&scene(false), &mut g).0;
        assert_eq!(
            thrown.reception.pass_miss_rad,
            k.miss_reckoned(hands, 1.0, reading),
            "a throw leaves the hands"
        );
        assert_eq!(
            kicked.reception.pass_miss_rad,
            k.miss_reckoned(passing, foot, reading),
            "a kick leaves the foot"
        );
    }

    /// Twin test (ADR-064, SIM 134): the same defender in his own area, a
    /// forward on him, the same ball coming; only how sure he is to keep
    /// it once controlled changes. Sure to keep it, he controls; sure to
    /// be robbed first, he clears it first time.
    #[test]
    fn a_defender_who_would_be_robbed_clears_first_time() {
        use std::collections::BTreeMap;
        let me = PlayerId::new(2, 0);
        let mate = PlayerId::new(5, 0);
        let forward = PlayerId::new(109, 0);
        let mut positions = BTreeMap::new();
        positions.insert(me, (800, 3000));
        positions.insert(mate, (3000, 1000));
        positions.insert(forward, (950, 3100));
        // Their men upfield, where a clearance comes down.
        let upfield: Vec<PlayerId> = (0..3).map(|k| PlayerId::new(110 + k, 0)).collect();
        for (k, y) in [680, 3400, 6120].into_iter().enumerate() {
            positions.insert(upfield[k], (4800, y));
        }
        let mut opponents = vec![forward];
        opponents.extend(upfield);
        let scene = crate::read::PerceivedScene {
            own_pace_cm_per_tick: 0.0,
            ball_foot: None,
            shift: None,
            actor: me,
            teammates: vec![me, mate],
            opponents,
            positions,
            goal: (10500, 3400),
            own_goal: (0, 3400),
            ground_keep: 0.957,
            keeper: None,
            keeper_reach_cm: 0.0,
            can_carry: false,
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
            reception: crate::read::ReceptionReckoning::default(),
        };
        let mut g = GroundTruth::new(42, ds_core::ids::MatchId::new(1, 0));
        let a = Actor::new(me);
        assert!(
            a.first_time(&scene, &mut g, (true, 1.0)).is_none(),
            "sure to keep it: he controls"
        );
        assert!(
            a.first_time(&scene, &mut g, (true, 0.0)).is_some(),
            "sure to be robbed: he clears"
        );
    }
}
