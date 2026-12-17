//! The duels plugin (ADR-063 §4; ADR-042, ADR-053).
//!
//! The duels plugin (ADR-063 §4; ADR-042, ADR-053): the challenge on the carrier, how the defender goes in, how the carrier answers, the ball loose from a contact.
//! Moved here from `state.rs` (2026-11-15) as methods of the match state
//! they act on.

use ds_match_api::{MatchPlugin, PluginCard};

use crate::state::prelude::*;

/// The duels.
#[derive(Debug, Clone, Copy, Default)]
pub struct Duels;

impl MatchPlugin for Duels {
    fn card(&self) -> PluginCard {
        crate::registry::card("duels")
    }
}

impl MatchState {
    /// The challenge is the defender's choice (ADR-049, ADR-042): a player
    /// who chose to challenge, and has the carrier within reach, tries to
    /// win the ball, once per choice. The contact decides, with no die
    /// (`resolve_duel`; the goalkeeper's one-on-one reads his goalkeeping);
    /// if the challenger wins, the ball is his. The one who lost the ball
    /// does not win it back at once.
    pub(crate) fn challenge_carrier(&mut self, ctx: &mut MatchContext<'_>, tick: u64) {
        // A restart waiting: the ball is out of play (SIM 150).
        if self.waiting.is_some() {
            return;
        }
        let Some(carrier) = self.spatial.carrier() else {
            return;
        };
        // A dead ball is not challenged (Laws 13-17): until the taker
        // plays it, the restart is his.
        // Nor the ball in the keeper's hands (Law 12).
        if self.pending.is_some() || self.restart_pass.is_some() || self.in_hands == Some(carrier) {
            return;
        }
        let ball = self.spatial.ball();
        let duel = ctx.hidden.duel_balance();
        let reach = i64::from(duel.reach_cm);
        let slide_reach = duel.slide_reach_cm();
        let (_, opponents) = self.squads(ctx);
        let keeper = Some(self.spatial.goalkeeper(self.possession == Possession::Away));
        let ids: Vec<PlayerId> = opponents.players.iter().map(|p| p.id).collect();
        let Some(challenger) = self.nearest_challenger(&ids, ball, slide_reach, tick) else {
            return;
        };
        let in_reach = self
            .spatial
            .agent(challenger)
            .is_some_and(|a| distance_squared(a.position, ball) <= reach * reach);
        let Some(tackle) = self.how_he_goes_in(ctx, (carrier, challenger), keeper, in_reach) else {
            return;
        };
        // One attempt per choice: then he keeps pressing until he chooses again.
        self.spatial
            .set_act(challenger, ds_orchestrator::OffBallAct::Press);
        if tackle == ds_calculator::duel::TackleKind::Jockey {
            self.jockey_pressure(ctx, tick, carrier, challenger, ball);
            return;
        }
        let (from_behind, approach) = self.challenge_geometry(ctx, carrier, challenger, ball);
        let stakes = Self::duel_stakes(
            ctx,
            carrier,
            ball,
            self.spatial.agent(challenger).map_or(ball, |a| a.position),
        );
        let outcome = ctx.hidden.resolve_duel(&ds_orchestrator::DuelContext {
            attacker: carrier,
            defender: challenger,
            duel_type: if Some(challenger) == keeper {
                ds_orchestrator::DuelType::WithGoalkeeper
            } else {
                ds_orchestrator::DuelType::Ground
            },
            tackle,
            from_behind,
            approach_cm_per_tick: approach,
            stakes,
            carrier_on_ball: self.spatial.ball_at_feet(),
        });
        self.emit_contact(ctx, tick, carrier, challenger, &outcome);
        let down = if tackle == ds_calculator::duel::TackleKind::Slide {
            duel.slide_recovery_ticks
        } else {
            duel.retry_ticks
        };
        if outcome.foul_committed.is_some() {
            self.challenges.insert(challenger, tick + down);
            let facts = crate::rules::FoulFacts {
                slide: tackle == ds_calculator::duel::TackleKind::Slide,
                from_behind,
                approach_milli: approach * 1000 / duel.speed_ref_cm_per_tick.max(1),
                denial: crate::rules::Denial::No,
            };
            self.apply_foul(
                ctx,
                tick,
                (carrier, challenger),
                facts,
                outcome.ball_retained,
            );
            return;
        }
        if outcome.loose {
            self.loose_from_contact(challenger, ball, duel.loose_speed_cm_per_tick);
            self.challenges.insert(challenger, tick + down);
        } else if outcome.winner == challenger {
            self.strike_won_ball((carrier, challenger), ball, tick, &duel);
        } else if outcome.answer == Some(ds_calculator::duel::CarrierAnswer::TakeOn) {
            self.beaten_by_dribble(
                ctx,
                tick,
                (carrier, challenger),
                down.max(duel.beaten_ticks),
                "take_on",
            );
        } else {
            // Beaten, he needs time to recover before he can try again; a
            // slide that missed leaves him on the ground longer.
            self.challenges.insert(challenger, tick + down);
        }
    }

    /// ADR-126: the defender who wins the tackle strikes the ball, he is
    /// not handed it. It leaves along his line through the ball at the
    /// contact's speed, as the contact nobody wins (`loose_from_contact`);
    /// who has it then is who gets there first (ADR-052), him and his mates
    /// included, and over the line it is out like any ball. Before, he had
    /// it at his feet in the same tick: after a real won tackle the next
    /// man on the ball is a mate 53% of the time, the winner 37%, an
    /// opponent 9% (raw Wyscout, `L0-CALIBRATION.md`).
    pub(crate) fn strike_won_ball(
        &mut self,
        (carrier, challenger): (PlayerId, PlayerId),
        ball: (i32, i32),
        tick: u64,
        duel: &ds_calculator::duel::DuelBalance,
    ) {
        self.loose_from_contact(challenger, ball, duel.loose_speed_cm_per_tick);
        // The man who lost it cannot win it back at once (no ping-pong).
        self.challenges.insert(carrier, tick + duel.retry_ticks);
    }

    /// Of the men who chose to challenge and can reach the ball with a
    /// slide, the nearest goes in first (ADR-052: who gets there first).
    /// Before, the first in the squad's order did, however far he was — the
    /// same reading `block_shot` fixed for the man in a shot's way (T6).
    fn nearest_challenger(
        &self,
        opponents: &[PlayerId],
        ball: (i32, i32),
        slide_reach: i64,
        tick: u64,
    ) -> Option<PlayerId> {
        opponents
            .iter()
            .copied()
            .filter(|id| {
                self.spatial.act(*id) == Some(ds_orchestrator::OffBallAct::Challenge)
                    && self.challenges.get(id).is_none_or(|t| tick >= *t)
                    && self.spatial.agent(*id).is_some_and(|a| {
                        distance_squared(a.position, ball) <= slide_reach * slide_reach
                    })
            })
            .min_by_key(|id| {
                self.spatial.agent(*id).map_or((i64::MAX, 0), |a| {
                    (distance_squared(a.position, ball), id.slot())
                })
            })
    }

    /// The man who only jockeys makes no tackle, but his near pressure still
    /// tests the carrier's answer with the duel's own deterministic reading
    /// (SIM 170, ADR-086). A failed answer makes the ball loose from the
    /// carrier's touch, not a tackle by the jockey.
    fn jockey_pressure(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        carrier: PlayerId,
        challenger: PlayerId,
        ball: (i32, i32),
    ) {
        let duel = ctx.hidden.duel_balance();
        let (from_behind, approach) = self.challenge_geometry(ctx, carrier, challenger, ball);
        let stakes = Self::duel_stakes(
            ctx,
            carrier,
            ball,
            self.spatial.agent(challenger).map_or(ball, |a| a.position),
        );
        let mut outcome = ctx.hidden.resolve_duel(&ds_orchestrator::DuelContext {
            attacker: carrier,
            defender: challenger,
            duel_type: ds_orchestrator::DuelType::Ground,
            tackle: ds_calculator::duel::TackleKind::Jockey,
            from_behind,
            approach_cm_per_tick: approach,
            stakes,
            carrier_on_ball: self.spatial.ball_at_feet(),
        });
        // OI-114 (ADR-102): the same band reads a near pressure, with a
        // threshold of its own from the sourced 6.6% of pressures that end
        // in a foul. The keeper still calls Law 12; the player only chose
        // how to press.
        if outcome.foul_committed.is_some() {
            self.emit_contact(ctx, tick, carrier, challenger, &outcome);
            let facts = crate::rules::FoulFacts {
                slide: false,
                from_behind,
                approach_milli: approach * 1000 / duel.speed_ref_cm_per_tick.max(1),
                denial: crate::rules::Denial::No,
            };
            self.apply_foul(
                ctx,
                tick,
                (carrier, challenger),
                facts,
                outcome.ball_retained,
            );
            self.challenges.insert(challenger, tick + duel.retry_ticks);
            return;
        }
        self.challenges
            .insert(challenger, tick + duel.retry_ticks / 2);
        if !outcome.ball_retained {
            outcome.loose = true;
            self.emit_contact(ctx, tick, carrier, challenger, &outcome);
            self.loose_from_contact(challenger, ball, duel.loose_speed_cm_per_tick);
        } else if outcome.answer == Some(ds_calculator::duel::CarrierAnswer::TakeOn) {
            // Same answer, same consequence as in a tackle: he took the
            // man on and kept the ball, so the man is beaten and the
            // take-on is remembered until he gets past him. Tell the duel
            // too: the take-on won is an attacking duel won (DD-84), and a
            // Dribble without its Duel is not that event.
            self.emit_contact(ctx, tick, carrier, challenger, &outcome);
            self.beaten_by_dribble(
                ctx,
                tick,
                (carrier, challenger),
                duel.beaten_ticks,
                "protection",
            );
        }
    }

    /// Taken on and beaten at the contact (ADR-042 step c): the man is left
    /// behind for `down` ticks. Wyscout's won take-on is the attacking ground
    /// duel won with the take-on tag, not the later run past him (RUN 77), so
    /// the act is told here, whether or not he gets past before his next touch.
    pub(crate) fn beaten_by_dribble(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        (carrier, challenger): (PlayerId, PlayerId),
        down: u64,
        kind: &str,
    ) {
        self.challenges.insert(challenger, tick + down);
        self.spatial
            .set_act(challenger, ds_orchestrator::OffBallAct::Hold);
        self.emit_event(
            ctx,
            tick,
            Some(ActorId::Player(carrier)),
            EventType::Dribble,
            serde_json::json!({ "won": challenger.slot(), "kind": kind }),
        );
    }

    /// What the carrier imagines is at stake in a challenge (ADR-052 §3):
    /// the space he keeps, the space a few metres past the man towards
    /// the goal he attacks, and what the opponents would have where he is.
    pub(crate) fn duel_stakes(
        ctx: &MatchContext<'_>,
        carrier: PlayerId,
        ball: (i32, i32),
        challenger_at: (i32, i32),
    ) -> (f64, f64, f64) {
        let (length, width) = pitch_cm(ctx);
        let home = ctx.match_.home.players.iter().any(|p| p.id == carrier);
        let (goal, other) = if home {
            ((length, width / 2), (0, width / 2))
        } else {
            ((0, width / 2), (length, width / 2))
        };
        // Past the man (OI-103, SIM 137, DD-5): on the other side of him,
        // where taking him on takes the carrier, the space he was closing.
        // A man goal-side of him is worth beating; one at his back is not.
        // Before, past was always 4 m nearer the goal, wherever the man was,
        // and the carrier took him on in half the contacts (Wyscout 18.6%).
        let past = (
            (2 * challenger_at.0 - ball.0).clamp(0, length),
            (2 * challenger_at.1 - ball.1).clamp(0, width),
        );
        (
            ds_orchestrator::read::space_value(ball, goal, other),
            ds_orchestrator::read::space_value(past, goal, other),
            ds_orchestrator::read::space_value(ball, other, goal),
        )
    }

    /// How the challenger goes in: his choice (ADR-042 §2, amended); the
    /// keeper goes in on his feet, inside his area (ADR-049). `None`: the
    /// keeper is not within reach.
    pub(crate) fn how_he_goes_in(
        &self,
        ctx: &mut MatchContext<'_>,
        (carrier, challenger): (PlayerId, PlayerId),
        keeper: Option<PlayerId>,
        in_reach: bool,
    ) -> Option<ds_calculator::duel::TackleKind> {
        let ball = self.spatial.ball();
        // How he goes in is his choice (ADR-042 §2, amended); the keeper
        // goes in on his feet, inside his area (ADR-049).
        if Some(challenger) == keeper {
            return in_reach.then_some(ds_calculator::duel::TackleKind::Standing);
        }
        {
            // In his own penalty area he is careful (a foul is a penalty).
            let defending_home = !ctx.match_.home.players.iter().any(|p| p.id == carrier);
            let in_area = in_keeper_box(
                ball,
                defending_home,
                pitch_cm(ctx),
                &ctx.hidden.offball_balance(),
            );
            let booked = self.cautioned.contains(&challenger);
            Some(
                ctx.hidden
                    .choose_tackle(challenger, (in_reach, in_area, booked)),
            )
        }
    }

    /// The contact's geometry (ADR-042 §4): whether the challenger comes
    /// from behind the carrier (from the side the carrier is leaving), and
    /// how fast he arrives, cm/tick.
    pub(crate) fn challenge_geometry(
        &self,
        ctx: &MatchContext<'_>,
        carrier: PlayerId,
        challenger: PlayerId,
        ball: (i32, i32),
    ) -> (bool, i32) {
        let ch = self
            .spatial
            .agent(challenger)
            .map(|a| (a.position, a.velocity));
        let carrier_home = ctx.match_.home.players.iter().any(|p| p.id == carrier);
        let forward = if carrier_home { 1 } else { -1 };
        let from_behind = ch.is_some_and(|(p, _)| (p.0 - ball.0) * forward < -50);
        #[allow(clippy::cast_possible_truncation)]
        let approach = ch.map_or(0, |(_, v)| {
            dmath::hypot(f64::from(v.0), f64::from(v.1)) as i32
        });
        (from_behind, approach)
    }

    /// Neither has it: the ball runs from the contact, away from the
    /// defender, for whoever gets there (ADR-042, amended).
    pub(crate) fn loose_from_contact(
        &mut self,
        challenger: PlayerId,
        ball: (i32, i32),
        speed: i32,
    ) {
        let from = self.spatial.agent(challenger).map_or(ball, |a| a.position);
        let (dx, dy) = (f64::from(ball.0 - from.0), f64::from(ball.1 - from.1));
        let len = dmath::hypot(dx, dy).max(1.0);
        let sp = f64::from(speed);
        #[allow(clippy::cast_possible_truncation)]
        let v = ((dx / len * sp) as i16, (dy / len * sp) as i16, 0);
        self.spatial.set_carrier(None);
        self.spatial.set_ball_in_flight((ball.0, ball.1, 0), v);
    }

    /// The contact's events: a `Duel`, and a `Tackle` when the defender wins
    /// it; a loose ball is a duel nobody won (`loose: true`).
    pub(crate) fn emit_contact(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        carrier: PlayerId,
        challenger: PlayerId,
        outcome: &ds_orchestrator::DuelOutcome,
    ) {
        if outcome.loose {
            self.emit_event(
                ctx,
                tick,
                Some(ActorId::Player(carrier)),
                EventType::Duel,
                serde_json::json!({ "winner_slot": carrier.slot(), "loose": true, "against": challenger.slot() }),
            );
            return;
        }
        let fact = crate::fact::Fact::Contact {
            attacker: carrier,
            defender: challenger,
            winner: outcome.winner,
        };
        for c in crate::fact::classify(&fact) {
            self.emit_event(ctx, tick, c.actor, c.event_type, c.fields);
        }
    }
}

#[cfg(test)]
mod tests {
    use ds_match_api::MatchPlugin;

    /// Twin test (OI-103, SIM 137, DD-5): the same carrier, the same man
    /// coming at him; only where the man stands changes. Goal-side of him,
    /// beating him is worth more than keeping the ball; at his back,
    /// beating him gains nothing over keeping it.
    #[test]
    fn a_man_in_front_is_worth_beating_one_behind_is_not() {
        use crate::context::MatchContext;
        use ds_stats::EventChain;
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let mut hidden = ds_orchestrator::GroundTruth::new(42, m.id);
        let mut chain = EventChain::new();
        let ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            config: crate::context::MatchConfig::default(),
            trace: None,
        };
        let carrier = m.home.players[6].id;
        let ball = (6000, 3400);
        let stakes =
            |man: (i32, i32)| crate::state::MatchState::duel_stakes(&ctx, carrier, ball, man);
        let (keep, past_front, _) = stakes((6200, 3400));
        let (_, past_behind, _) = stakes((5800, 3400));
        assert!(past_front > keep, "front: past {past_front} keep {keep}");
        assert!(past_behind < keep, "behind: past {past_behind} keep {keep}");
    }

    /// ADR-052 twin, the same reading the block's T6 fixed in `block_shot`:
    /// two men of the same side chose to challenge. The one earlier in the
    /// lineup is 150 cm out (inside a slide's 168 cm, outside a standing
    /// 120 cm), the later one 30 cm from the ball. Only who is nearest
    /// changes. The man on the ball goes in; before, the first slot did,
    /// however far he was.
    #[test]
    fn the_man_nearest_the_ball_challenges_not_the_first_in_the_lineup() {
        use crate::context::MatchContext;
        use ds_orchestrator::OffBallAct;
        use ds_stats::EventChain;

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let carrier = m.home.players[7].id;
        let far = m.away.players[1].id;
        let near = m.away.players[6].id;
        let mut hidden = ds_orchestrator::GroundTruth::for_match(42, &m);
        let mut chain = EventChain::new();
        let mut ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            config: crate::context::MatchConfig::default(),
            trace: None,
        };
        let mut s = crate::state::MatchState::new(&m);
        let (bx, by) = (6_000, 3_400);
        assert!(s.spatial.set_position(carrier, (bx, by)));
        assert!(s.spatial.set_position(far, (bx - 150, by)));
        assert!(s.spatial.set_position(near, (bx - 30, by)));
        s.spatial.set_ball_in_flight((bx, by, 0), (0, 0, 0));
        s.spatial.set_carrier(Some(carrier));
        for id in [far, near] {
            s.spatial.set_act(id, OffBallAct::Challenge);
        }
        s.challenge_carrier(&mut ctx, 10_000);
        // The chosen man leaves `Challenge` (he presses, or holds if the
        // carrier beats him); the one left out keeps the act he chose.
        assert_ne!(
            s.spatial.act(near),
            Some(OffBallAct::Challenge),
            "the defender on the ball went in: far {:?}, near {:?}",
            s.spatial.act(far),
            s.spatial.act(near)
        );
        assert_eq!(
            s.spatial.act(far),
            Some(OffBallAct::Challenge),
            "a man 150 cm out does not take the duel from one on the ball"
        );
    }

    /// Twin (ADR-126): the same won tackle, the same two men, the same
    /// speeds; only where it happens changes. Near the touchline, with the
    /// defender coming from inside, the ball he strikes runs over the line;
    /// in the middle of the pitch it stops inside. In both he is not handed
    /// the ball: nobody has it at his feet after the contact.
    #[test]
    fn a_won_tackle_strikes_the_ball_and_near_the_line_it_goes_out() {
        use crate::context::MatchContext;
        use ds_stats::EventChain;

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let carrier = m.home.players[7].id;
        let defender = m.away.players[6].id;
        let mut hidden = ds_orchestrator::GroundTruth::for_match(42, &m);
        let mut chain = EventChain::new();
        let ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            config: crate::context::MatchConfig::default(),
            trace: None,
        };
        let (length, width) = crate::state::pitch_cm(&ctx);
        let duel = ds_calculator::duel::DuelBalance::load();
        // Where the ball stops if nobody touches it: v / (1 - friction).
        let stops_at = |y: i32| {
            let mut s = crate::state::MatchState::new(&m);
            let (bx, by) = (length / 2, y);
            assert!(s.spatial.set_position(carrier, (bx, by)));
            assert!(s.spatial.set_position(defender, (bx, by + 80)));
            s.spatial.set_ball_in_flight((bx, by, 0), (0, 0, 0));
            s.spatial.set_carrier(Some(carrier));
            s.strike_won_ball((carrier, defender), (bx, by), 10_000, &duel);
            assert_eq!(
                s.spatial.carrier(),
                None,
                "the winner is not handed the ball"
            );
            let vy = f64::from(s.spatial.ball_velocity().1);
            let keep = f64::from(s.spatial.ground_friction_milli()) / 1000.0;
            f64::from(by) + vy / (1.0 - keep)
        };
        assert!(stops_at(300) < 0.0, "near the line it runs out");
        let middle = stops_at(width / 2);
        assert!(
            middle > 0.0 && middle < f64::from(width),
            "in the middle it stays in"
        );
    }

    #[test]
    fn the_plugin_has_its_card() {
        assert!(super::Duels.card().is_valid());
        assert_eq!(super::Duels.card().name, "duels");
    }

    /// SIM 170: the same carrier, the same man jockeying him from the same
    /// spot, the same abilities. Only the ball's place changes: under his foot
    /// he answers the pressure and keeps it; rolling ahead, between two
    /// touches, he cannot answer and the pressure makes him lose it — the
    /// ball comes loose from his own touch, not from a tackle by the jockey.
    #[test]
    fn pressure_tests_the_carrier_answer_not_the_mans_tackle() {
        use crate::context::MatchContext;
        use ds_stats::EventChain;

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let mut hidden = ds_orchestrator::GroundTruth::for_match(42, &m);
        let jockey = m
            .away
            .players
            .iter()
            .skip(1) // the keeper is special-cased, never jockeys
            .map(|p| p.id)
            .find(|id| {
                hidden.choose_tackle(*id, (false, true, false))
                    == ds_calculator::duel::TackleKind::Jockey
            })
            .expect("an outfield player who jockeys in the fixture");
        let carrier = m.home.players[7].id;

        let scene = |at_foot: bool| {
            let mut hidden = ds_orchestrator::GroundTruth::for_match(42, &m);
            let depth = hidden.offball_balance().keeper_box_depth_cm;
            let mut chain = EventChain::new();
            let mut ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: crate::context::MatchConfig::default(),
            };
            let mut s = crate::state::MatchState::new(&m);
            // The away keeper's box, beyond a standing reach but inside the
            // slide's, where the outfield man chose to jockey (duel.json).
            // He stands at the same spot in both scenes; only the ball moves.
            let (length, width) = crate::state::pitch_cm(&ctx);
            let at = length - depth + 50;
            let y = width / 2;
            let ball = if at_foot { at } else { at + 60 };
            assert!(s.spatial.set_position(carrier, (at, y)));
            assert!(s.spatial.set_position(jockey, (at - 10, y + 130)));
            s.spatial.set_ball_in_flight((ball, y, 0), (0, 0, 0));
            s.spatial.set_carrier(Some(carrier));
            s.spatial
                .set_act(jockey, ds_orchestrator::OffBallAct::Challenge);
            s.challenge_carrier(&mut ctx, 10_000);
            s.spatial.carrier()
        };

        assert_eq!(scene(true), Some(carrier), "at his foot he keeps it");
        assert_eq!(scene(false), None, "rolling ahead he loses it to pressure");
    }

    /// Loop: the tackle branch remembers a won `TakeOn`; the jockey branch
    /// must remember the same answer in the same scene.
    #[test]
    fn a_take_on_against_a_jockey_is_remembered() {
        use crate::context::MatchContext;
        use ds_stats::EventChain;

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let carrier = m.home.players[1].id;
        let jockey = m.away.players[5].id;
        let mut hidden = ds_orchestrator::GroundTruth::for_match(42, &m);
        let mut chain = EventChain::new();
        let mut ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            config: crate::context::MatchConfig::default(),
            trace: None,
        };
        let mut s = crate::state::MatchState::new(&m);
        let (length, width) = crate::state::pitch_cm(&ctx);
        let at = length / 2;
        let y = width / 2;
        assert!(s.spatial.set_position(carrier, (at, y)));
        assert!(s.spatial.set_position(jockey, (at - 60, y + 60)));
        s.spatial.set_ball_in_flight((at, y, 0), (0, 0, 0));
        s.spatial.set_carrier(Some(carrier));
        s.spatial
            .set_act(jockey, ds_orchestrator::OffBallAct::Challenge);
        s.jockey_pressure(&mut ctx, 10_000, carrier, jockey, (at, y));
        assert_eq!(s.spatial.carrier(), Some(carrier), "same scene, ball kept");
        assert!(
            chain
                .events()
                .iter()
                .any(|e| e.event_type == ds_stats::EventType::Dribble),
            "a won TakeOn under jockey pressure must be told"
        );
        assert!(
            chain.events().iter().any(|e| {
                e.event_type == ds_stats::EventType::Duel
                    && e.fields.get("aerial").and_then(serde_json::Value::as_bool) != Some(true)
            }),
            "the won take-on is an attacking ground duel (DD-84)"
        );
    }

    /// SIM 214: beating a second man before getting past the first must not
    /// forget the first take-on. Only the number of men beaten changes.
    #[test]
    fn a_second_man_beaten_does_not_erase_the_first() {
        use crate::context::MatchContext;
        use ds_stats::{EventChain, EventType};

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let carrier = m.home.players[6].id;
        let first = m.away.players[1].id;
        let second = m.away.players[2].id;
        let scene = |two: bool| {
            let mut hidden = ds_orchestrator::GroundTruth::for_match(42, &m);
            let mut chain = EventChain::new();
            let mut ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: crate::context::MatchConfig::default(),
            };
            let mut s = crate::state::MatchState::new(&m);
            let (length, width) = crate::state::pitch_cm(&ctx);
            let y = width / 2;
            assert!(s.spatial.set_position(carrier, (length / 2, y)));
            assert!(s.spatial.set_position(first, (length / 2 - 200, y)));
            assert!(s.spatial.set_position(second, (length / 2 - 300, y + 100)));
            s.spatial.set_carrier(Some(carrier));
            s.beaten_by_dribble(&mut ctx, 100, (carrier, first), 80, "take_on");
            if two {
                s.beaten_by_dribble(&mut ctx, 101, (carrier, second), 80, "take_on");
            }
            chain
                .events()
                .iter()
                .filter(|e| e.event_type == EventType::Dribble)
                .count()
        };
        assert_eq!(scene(false), 1);
        assert_eq!(scene(true), 2);
    }
}
