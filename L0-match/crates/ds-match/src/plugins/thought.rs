//! The thought plugin (ADR-063 §4; ADR-052).
//!
//! The thought plugin (ADR-063 §4; ADR-052): every player decides, off the ball first, then the carrier (decision A).
//! Moved here from `state.rs` (2026-11-15) as methods of the match state
//! they act on.

use ds_match_api::{MatchPlugin, PluginCard};

use crate::state::prelude::*;
use crate::trace::DecisionRecord;

/// The thought.
#[derive(Debug, Clone, Copy, Default)]
pub struct Thought;

impl MatchPlugin for Thought {
    fn card(&self) -> PluginCard {
        crate::registry::card("thought")
    }
}

impl MatchState {
    /// The decision layer of the tick: elect the actor, resolve his
    /// latency, choose his action, execute the branch. This method is not
    /// the tick: the tick is the time and the substrate (ball, movement,
    /// coverage), this method is the decision that happens *at* the tick.
    /// The orchestrator calls `tick` then `decide` for every absolute tick;
    /// the tick does not know the latency, the decision does (IDEA-DESIGN-011,
    /// capture 2026-11-09 fourth pause: "togliere al tick il potere di
    /// decidere chi agisce").
    ///
    /// Declared distance from the ideal: the substrate (movement, coverage)
    /// is still inside `tick`. The tick is decision-free, which is the
    /// part that mattered; making the tick a pure counter is a separate
    /// refactor, tracked as a note on IDEA-011.
    ///
    /// # Panics
    /// Panics if the trace sink lock is poisoned (another thread panicked
    /// while holding it). Should not happen in single-threaded simulation.
    #[allow(clippy::too_many_lines, clippy::redundant_clone)]
    pub fn decide(&mut self, tick: u64, ctx: &mut MatchContext<'_>) {
        self.remember(ctx.hidden);
        self.decide_off_ball(tick, ctx);
        // Only the player who has the ball plays it: the carrier is a
        // physical fact, not a role the engine assigns by distance (OI-97;
        // before, the ball left from the nearest man's position, a teleport).
        // Without a carrier nobody decides: the players move, and the first
        // to reach the ball controls it (ADR-041 §5).
        let Some(attacker) = self.spatial.carrier() else {
            self.last_carrier = None;
            return;
        };
        if self.last_carrier != Some(attacker) {
            self.last_carrier = Some(attacker);
            self.carrier_decided = false;
            // A clock set by another man's reception is not his.
            if self.clock_from_reception != Some(attacker) {
                self.clock_from_reception = None;
            }
        }

        // IDEA-DESIGN-011 (R.1-latency): the actor decides when he is due,
        // not when a die says so. The latency is the actor's own pace,
        // resolved from his `decision_making` (ADR-035: no die). If the
        // actor is not due, the tick advances the body and the scene (above)
        // and returns; nothing needs deciding yet.
        let mut due_at = self.latencies.get(&attacker).copied().unwrap_or(0);
        // A receiver who is already standing on the ball with nowhere to
        // take it has nothing to execute: the clock of his last possession
        // is all that holds him. He reads once now, then his choice (even
        // `Hold`) stands for the rest of the clock. A moving carrier keeps
        // his pace (SIM 184).
        // Not a clock his reception has just set (SIM 203, T32): having
        // controlled it he decides after his own time, standing or not
        // (ADR-044 §6). Before, a receiver standing still decided on the
        // tick he had it, and the game ran at twice its pace.
        if !self.carrier_decided
            && self.clock_from_reception != Some(attacker)
            && tick < due_at
            && self.spatial.ball_at_feet()
            && self.spatial.carry_target().is_none()
            && self
                .spatial
                .agent(attacker)
                .is_some_and(|a| a.velocity == (0, 0))
        {
            due_at = tick;
        }
        if tick < due_at {
            return;
        }
        // He plays the ball when it is at his foot: between two touches it
        // rolls ahead of him, and he meets it first (plan L0-CLOSE 11).
        if !self.spatial.ball_at_feet() {
            return;
        }
        self.carrier_decided = true;

        let (teammates, opponents): (Vec<PlayerId>, Vec<PlayerId>) = {
            let (own, other) = self.squads(ctx);
            (
                own.players.iter().map(|p| p.id).collect(),
                other.players.iter().map(|p| p.id).collect(),
            )
        };
        // The middle of the goal on this pitch (code audit C1: it was
        // written as 3400, the middle of a 68 m pitch only).
        let (length, width) = pitch_cm(ctx);
        let goal = match self.possession {
            Possession::Home => (length, width / 2),
            Possession::Away => (0, width / 2),
        };

        // Scene terms for the latency (ADR-044 §6: the duration is in
        // the relation). Both are geometric and in [0, 1]; the formula
        // weights them in `L0-match/balance/latency.json`.
        let (crowding, nearest_threat) = self.latency_scene(attacker, &opponents);
        // The same staggered glance `move_agents` uses (ADR-034): no second
        // clock, no new constant. Zero when he looks this very tick.
        let every = ctx.hidden.scan_interval_ticks(
            attacker,
            (
                self.scan_balance.scan_rate_min_per_s,
                self.scan_balance.scan_rate_max_per_s,
            ),
            10.0,
        );
        let ticks_to_scan = (every - (tick + u64::from(attacker.slot())) % every) % every;
        let latency = ctx
            .hidden
            .resolve_latency(&ds_orchestrator::LatencyContext {
                player: attacker,
                crowding,
                nearest_threat,
                fatigue: self
                    .bodies
                    .get(&attacker)
                    .map_or(0.0, crate::spatial::PlayerBody::mind_fatigue),
                ticks_to_scan,
            });
        self.latencies
            .insert(attacker, tick.saturating_add(latency.ticks));

        // A player looks at what he is about to play: he turns to the goal.
        if let Some(h) = self
            .spatial
            .agent(attacker)
            .and_then(|a| crate::perception::heading_towards(a.position, goal))
        {
            if let Some(am) = self.spatial.agent_mut(attacker) {
                am.heading = h;
            }
        }
        // Their keeper is the man in goal now (SIM 196, T22): the one who
        // took the gloves after a substitution or a send-off. Before
        // `SIM_VERSION` 74 this was `slot() == 0`, true only of the home
        // keeper: a home shooter never saw the away keeper as a keeper.
        let gk = Some(self.spatial.goalkeeper(self.possession == Possession::Away));
        // Room to carry: farther from the goal than the edge of the box,
        // and not blocked. A carrier who has not got anywhere since his last
        // decision is blocked (an opponent in his way) and plays the ball
        // instead of pushing again (OI-97: one carrier stood 38 minutes
        // against a centre back, and the whole match with him).
        let here = self.spatial.agent(attacker).map(|a| a.position);
        let blocked = matches!(
            (self.last_decision, here),
            (Some((who, then)), Some(now)) if who == attacker && distance_squared(then, now) < 50 * 50
        );
        self.last_decision = here.map(|p| (attacker, p));
        let can_carry = !blocked
            && here.is_some_and(|p| {
                let d = distance_squared(p, goal);
                let stop = i64::from(self.carry_balance.carry_stop_from_goal_cm) + 100;
                d > stop * stop
            });
        let keep = ctx.hidden.save_balance();
        let keeper_reach_cm = gk
            .and_then(|g| self.bodies.get(&g))
            .map_or(0.0, |b| keep.standing_reach_cm(b.height_cm));
        let own_goal = (i32::from(ctx.match_.pitch.length_m) * 100 - goal.0, goal.1);
        let mut scene = scene_from(
            &self.spatial,
            attacker,
            (goal, own_goal),
            teammates,
            opponents.clone(),
            (gk, keeper_reach_cm),
            can_carry,
        );
        // DD-116: he knows his own pace with the ball, the same the engine
        // will apply when he carries it. The others keep their believed pace.
        scene.own_pace_cm_per_tick = ctx.hidden.own_pace_cm_per_tick(attacker);
        // He places every man where he has seen him, not where he is: a man
        // he never saw is not in his scene (OI-106, decision A).
        scene.positions = self.as_seen_by(attacker, std::mem::take(&mut scene.positions));
        // He sees how tall each man is, and knows his mates (OI-102, SIM 149).
        // The same reading is filled for the man playing a loose ball first
        // time (SIM 239).
        crate::state::fill_reception_reading(&self.bodies, &self.intesa, attacker, &mut scene);
        scene.penalty_kick = self.restart_pass == Some(crate::rules::RestartKind::Penalty);
        scene.throw_in = self.restart_pass == Some(crate::rules::RestartKind::ThrowIn);
        scene.dead_ball = self.restart_pass.is_some();
        scene.strike_error_rad = ctx.hidden.strike_error_he_expects(
            attacker,
            self.spatial.agent(attacker).map_or(0.0, |a| {
                dmath::hypot(f64::from(a.velocity.0), f64::from(a.velocity.1))
            }),
            self.bodies.get(&attacker).map_or(0.0, |b| b.fatigue),
        );
        // How far from a man's feet a ball passing him is his (SIM 194):
        // the control radius every reach is read from.
        scene.reception.control_radius_cm =
            f64::from(self.reception_balance.loose_control_radius_cm);
        // What he sees coming (plan L0-CLOSE 11, holding the ball up; the
        // maintainer: "pensa a cosa pensa ed immagina un giocatore"): the
        // players he sees, where they will be by his next decision, going
        // as they are going. A teammate running up he sees arriving; an
        // opponent getting back, too.
        let soon = latency.ticks;
        let (length, width) = pitch_cm(ctx);
        scene.soon = crate::perception::visible_to(&self.spatial, attacker)
            .into_iter()
            .filter(|id| *id != attacker)
            .filter_map(|id| {
                self.spatial.agent(id).map(|a| {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                    let ahead = |p: i32, v: i16, max: i32| {
                        (i64::from(p) + i64::from(v) * soon as i64).clamp(0, i64::from(max)) as i32
                    };
                    (
                        id,
                        (
                            ahead(a.position.0, a.velocity.0, length),
                            ahead(a.position.1, a.velocity.1, width),
                        ),
                    )
                })
            })
            .collect();
        scene.shield_keep = ctx.hidden.shield_confidence(attacker);
        // How the players he sees are moving, and the teammates he may serve
        // (a player looks at the teammate he plays to: the cone does not
        // filter the pass target, SIM_VERSION 15, the maintainer 2026-11-04):
        // he plays the pass into a run. Before, a teammate behind him was
        // served where he stood, not where he was running (OI-98: a back
        // pass in his own box that the running teammate could not get back
        // to, and the ball rolled into the goal).
        scene.motion = crate::perception::visible_to(&self.spatial, attacker)
            .into_iter()
            .chain(scene.teammates.iter().copied())
            .filter_map(|id| self.spatial.agent(id).map(|a| (id, a.velocity)))
            .collect();
        // Two men nearer than his eye can tell apart look level to him
        // (ADR-062 (b)).
        scene.level_share = f64::from(self.scan_balance.level_threshold_mrad) / 1000.0;
        // The teammates he sees attacking the depth, and where they run to
        // (plan L0-CLOSE 10a: the through ball).
        let seen = crate::perception::visible_to(&self.spatial, attacker);
        let generic_pace =
            ds_calculator::thought::ThoughtBalance::load().believed_speed_cm_per_tick;
        for id in scene.teammates.iter().copied() {
            if !seen.contains(&id) || self.spatial.act(id) != Some(ds_orchestrator::OffBallAct::Run)
            {
                continue;
            }
            let Some(target) = self.spatial.act_target(id) else {
                continue;
            };
            scene.runs.insert(id, target);
            // SIM 179 (ADR-094): the through ball goes where he believes
            // this mate arrives. The dito is the run and the pace he sees;
            // the luna is how far he trusts that glimpse, by their intesa
            // and his game reading. A pair that knows each other leads the
            // pass differently from one that does not.
            let intesa = self.intesa.get(&(attacker, id)).copied().unwrap_or(0.0);
            let seen_pace = scene.motion.get(&id).map_or(generic_pace, |(vx, vy)| {
                #[allow(clippy::cast_precision_loss)] // cm/tick
                dmath::hypot(f64::from(*vx), f64::from(*vy))
            });
            let believed =
                ctx.hidden
                    .believed_run_pace(attacker, intesa, (seen_pace, generic_pace));
            scene.run_pace.insert(id, believed);
        }
        let (chosen_kind, choice_ctx, _) =
            ds_orchestrator::Actor::new(attacker).decide_with_context(&scene, ctx.hidden, tick);
        // Trace sink: record the decision at the moment it's made (ADR-123).
        // The sink holds an Arc<Mutex<Box<dyn TraceSink>>>; lock once per decision.
        // Derive a stable decision_id from match seed, possession, tick, actor
        let decision_id = crate::trace::decision_id(
            ctx.match_.seed.raw(),
            self.possession_ticks_seq, // possession_seq
            tick,
            attacker,
        );
        let chosen_kind_debug = format!("{chosen_kind:?}");
        let target = match chosen_kind {
            ds_orchestrator::ChoiceKind::Pass(r) | ds_orchestrator::ChoiceKind::Loft(r) => Some(r),
            ds_orchestrator::ChoiceKind::Through { to, .. } => Some(to),
            _ => None,
        };
        if let Some(trace) = &ctx.trace {
            let squad = self.squads(ctx).0;
            let offered_zones: Vec<crate::trace::OfferedZone> =
                self.active_offers
                    .iter()
                    .filter(|(pid, _)| **pid != attacker && Some(**pid) != gk)
                    .filter_map(|(pid, (offer_id, place))| {
                        squad.players.iter().find(|p| p.id == *pid).map(|p| {
                            crate::trace::OfferedZone {
                                offer_id: offer_id.clone(),
                                x_cm: place.0,
                                y_cm: place.1,
                                radius_cm: self.reception_balance.loose_control_radius_cm,
                                offered_by_role: p.role.as_str().to_string(),
                                offered_by: *pid,
                            }
                        })
                    })
                    .collect();
            let options: Vec<crate::trace::OptionRecord> = choice_ctx
                .candidates
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    // Link options to the offer of their own target (provenance
                    // at the off-ball source, never inferred geometrically).
                    let (target, offer_id) = match c.kind {
                        ds_orchestrator::ChoiceKind::Pass(r)
                        | ds_orchestrator::ChoiceKind::Loft(r) => {
                            let linked = offered_zones
                                .iter()
                                .find(|zone| zone.offered_by == r)
                                .map(|zone| zone.offer_id.clone());
                            (Some(r), linked)
                        }
                        ds_orchestrator::ChoiceKind::Through { to, .. } => (Some(to), None),
                        _ => (None, None),
                    };
                    crate::trace::OptionRecord {
                        option_id: format!("{decision_id}-{i}"),
                        kind: format!("{:?}", c.kind),
                        target,
                        geometric: c.geometric,
                        visibility: c.visibility,
                        admission_reason: "none".to_string(), // TODO: track admission reason
                        offer_id,
                        admitted: true, // TODO: track admitted
                    }
                })
                .collect();
            let chosen_option_id = options
                .iter()
                .find(|o| o.kind == chosen_kind_debug)
                .map_or_else(|| format!("{decision_id}-0"), |o| o.option_id.clone());

            trace.lock().unwrap().on_decision(DecisionRecord {
                decision_id: decision_id.clone(),
                seed: ctx.match_.seed.raw(),
                possession_seq: self.possession_ticks_seq,
                tick,
                actor: attacker,
                side: match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                },
                perception: crate::trace::PublicPerceivedScene::from_full(&scene),
                offered_zones,
                options,
                choice: crate::trace::ChoiceRecord {
                    option_id: chosen_option_id.clone(),
                    kind: chosen_kind_debug.clone(),
                    target,
                },
                chosen_option_id: chosen_option_id.clone(),
            });
            self.last_decision_id = Some(decision_id.clone());
            self.last_chosen_option_id = Some(chosen_option_id);
        }
        let chosen = match chosen_kind {
            ds_orchestrator::ChoiceKind::Pass(receiver)
            | ds_orchestrator::ChoiceKind::Loft(receiver) => ChosenAction::Pass {
                receiver,
                lofted: matches!(chosen_kind, ds_orchestrator::ChoiceKind::Loft(_)),
                at: None,
            },
            ds_orchestrator::ChoiceKind::Through { to, at } => ChosenAction::Pass {
                receiver: to,
                lofted: false,
                at: Some(at),
            },
            ds_orchestrator::ChoiceKind::Shoot {
                aim_y,
                power,
                contact_height,
            } => ChosenAction::Shoot {
                aim_y,
                power,
                contact_height,
            },
            ds_orchestrator::ChoiceKind::Duel => ChosenAction::Duel,
            ds_orchestrator::ChoiceKind::Advance => ChosenAction::Advance,
            ds_orchestrator::ChoiceKind::Carry { to } => ChosenAction::Carry(to),
            ds_orchestrator::ChoiceKind::Clear { to } => ChosenAction::Clear(to),
            ds_orchestrator::ChoiceKind::Hold => ChosenAction::Hold,
            ds_orchestrator::ChoiceKind::Shift => ChosenAction::Shift,
        };

        // Only the restart's first pass is free of offside: any other play
        // by the taker ends it.
        // A dead ball is kicked unchallenged: nobody presses it (Laws 13-14).
        let dead_ball = self.restart_pass.is_some();
        // The pressure on his kick, `[0, 100]`, from the kicker (SIM 197):
        // the same reading the shot meets and the passer reckons with.
        let kick_pressure = {
            let at = self
                .spatial
                .agent(attacker)
                .map_or_else(|| self.spatial.ball(), |a| a.position);
            self.kick_pressure_on(ctx, &opponents, at, dead_ball)
        };
        // The ball leaves the keeper's hands as he plays it.
        let from_hands = self.in_hands.take() == Some(attacker);
        // Law 12: a goal from the first kick of an indirect free kick does
        // not count, however the taker chooses to strike it (SIM 229).
        let indirect_free_kick =
            self.restart_pass == Some(crate::rules::RestartKind::IndirectFreeKick);
        // A penalty is a kick at the goal and nothing else (Law 14): a taker
        // who weighed anything else strikes it hard at the middle.
        let chosen = if self.restart_pass == Some(crate::rules::RestartKind::Penalty)
            && !matches!(chosen, ChosenAction::Shoot { .. })
        {
            ChosenAction::Shoot {
                aim_y: f64::from(goal.1),
                power: ds_orchestrator::ShotChoiceBalance::load().power_strong,
                contact_height: 0.0,
            }
        } else {
            chosen
        };
        if !matches!(chosen, ChosenAction::Pass { .. }) {
            self.restart_pass = None;
        }
        // The action belongs to the nearest agent; the ball follows.
        self.spatial.set_carrier(Some(attacker));
        if chosen == ChosenAction::Advance {
            // He carries the ball towards the goal he attacks
            // (IDEA-DESIGN-010); the ball follows him (`follow_carrier`).
            if let Some(a) = self.spatial.agent(attacker) {
                let (x, y) = a.position;
                let d = self.carry_balance.carry_distance_cm;
                // With room he carries the ball towards the goal; without
                // (blocked, or at the edge of the box with nothing on) he
                // turns away with it, towards the open pitch. Before
                // `SIM_VERSION` 50 he could only push towards the goal: a
                // carrier on the goal line with no pass stood there for
                // minutes, challenged every three seconds (seed 42, 70').
                let centre = (
                    i32::from(ctx.match_.pitch.length_m) * 50,
                    i32::from(ctx.match_.pitch.width_m) * 50,
                );
                let towards = if can_carry { goal } else { centre };
                let dx = towards.0 - x;
                let dy = towards.1 - y;
                let len = i64::from(dx).pow(2) + i64::from(dy).pow(2);
                let len = i32::try_from(len.isqrt()).unwrap_or(1).max(1);
                // Nobody dribbles into the goal: he carries the ball at most
                // to the edge of the box (`carry_stop_from_goal_cm`), where
                // he has to choose.
                let room = if can_carry {
                    len - self.carry_balance.carry_stop_from_goal_cm
                } else {
                    len
                };
                let step = d.min(room).max(0);
                self.spatial
                    .set_carry_target(Some((x + dx * step / len, y + dy * step / len)));
            }
            // Trace execution: carry/advance
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: None,
                            outcome: "carried".to_string(),
                            distance_cm: 0,
                            duration_ticks: 0,
                            delivery_type: "ground".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: false,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
        }
        if chosen == ChosenAction::Shift {
            // A touch inside, towards the middle, onto his better foot.
            let strong = ctx.hidden.strong_foot(attacker);
            self.spatial.set_ball_foot(Some(strong));
            if let Some(a) = self.spatial.agent(attacker) {
                let (x, y) = a.position;
                let mid = i32::from(ctx.match_.pitch.width_m) * 50;
                let step = (2 * crate::spatial::BODY_RADIUS_CM).min((mid - y).abs());
                self.spatial
                    .set_carry_target(Some((x, y + step * (mid - y).signum())));
            }
            // Trace execution: shift
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: None,
                            outcome: "shifted".to_string(),
                            distance_cm: 0,
                            duration_ticks: 0,
                            delivery_type: "ground".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: false,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
        }
        if chosen == ChosenAction::Hold {
            // He stays on it, his body between it and the man on him.
            let at = self.spatial.agent(attacker).map(|a| a.position);
            self.spatial.set_carry_target(at);
            // Trace execution: hold
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: None,
                            outcome: "held".to_string(),
                            distance_cm: 0,
                            duration_ticks: 0,
                            delivery_type: "ground".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: false,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
        }
        if let ChosenAction::Carry(to) = chosen {
            // Into the space he chose, as far as his carry goes.
            if let Some(a) = self.spatial.agent(attacker) {
                let (x, y) = a.position;
                let (dx, dy) = (to.0 - x, to.1 - y);
                let len = (i64::from(dx).pow(2) + i64::from(dy).pow(2)).isqrt();
                let len = i32::try_from(len).unwrap_or(1).max(1);
                let step = self.carry_balance.carry_distance_cm.min(len);
                self.spatial
                    .set_carry_target(Some((x + dx * step / len, y + dy * step / len)));
            }
            // Trace execution: carry
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: None,
                            outcome: "carried".to_string(),
                            distance_cm: 0,
                            duration_ticks: 0,
                            delivery_type: "ground".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: false,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
        }
        if matches!(chosen, ChosenAction::Carry(_) | ChosenAction::Advance) {
            // Running with it, the ball goes back to the foot of the side
            // where it is (ADR-031).
            self.spatial.set_ball_foot(None);
        }

        if let ChosenAction::Pass {
            receiver,
            lofted,
            at,
        } = chosen
        {
            // From the ball, where it is at his foot (plan L0-CLOSE 11).
            let (bx, by, _) = self.spatial.ball_3d();
            let from = (bx, by, 0);
            // A ground pass into the receiver's run, if the passer sees him
            // running: the same point he imagined (`read::lead_point`).
            let seen = crate::perception::visible_to(&self.spatial, attacker);
            let k = ctx.hidden.kick_balance();
            let keep = f64::from(self.spatial.ground_friction_milli()) / 1000.0;
            let to = at.map_or_else(
                || {
                    // A receiver no longer on the pitch: straight ahead, in
                    // the passer's own direction (SIM 253: before, `+x`
                    // for both sides, backwards for the away side).
                    let forward = if crate::perception::team_of(attacker) == 0 {
                        1
                    } else {
                        -1
                    };
                    self.spatial.agent(receiver).map_or(
                        (from.0 + 2000 * forward, from.1, from.2),
                        |a| {
                            let run = if lofted || !seen.contains(&receiver) {
                                (0, 0)
                            } else {
                                a.velocity
                            };
                            let p = ds_orchestrator::read::lead_point(
                                (from.0, from.1),
                                a.position,
                                run,
                                (keep, k.pass_arrive_cm_per_tick, k.speed(1.0, 0.5)),
                            );
                            (p.0, p.1, 0)
                        },
                    )
                },
                |p| (p.0, p.1, 0),
            );
            let params = self.reception_params(ctx);
            // From his hands the keeper throws it, if it is within his arm
            // (plan L0-CLOSE 10d); farther he kicks it. A throw-in is always
            // with the hands (Law 15), however far he throws it.
            let throw = scene.throw_in
                || (from_hands
                    && !lofted
                    && distance_squared((from.0, from.1), (to.0, to.1))
                        <= i64::from(ctx.hidden.kick_balance().throw_max_cm).pow(2));
            let ctx_pass = ds_orchestrator::PassContext {
                passer: attacker,
                foot: self.spatial.ball_foot(),
                from,
                to,
                throw,
                ground_friction_milli: self.spatial.ground_friction_milli(),
                air_friction_milli: self.spatial.air_friction_milli(),
                gait: self
                    .spatial
                    .agent(attacker)
                    .map_or(0.5, |a| f64::from(a.gait_milli) / 1000.0),
                lofted: lofted.then(|| self.spatial.gravity_cm_per_tick2()),
                #[allow(clippy::cast_precision_loss)]
                pressure: kick_pressure as f64 / 100.0,
            };
            let outcome = ctx.hidden.resolve_pass(&ctx_pass, &params);
            // A cross is the ball from wide into the area, lofted or low
            // (the low cross, the cut-back): not a keeper's throw (ADR-072).
            let cross = if throw {
                false
            } else {
                self.compute_cross(ctx, attacker, ((from.0, from.1), (to.0, to.1)))
            };
            // MD-25/F.4-c: carrier released at launch, ball flies, pending
            // resolves the possession (MD-37).
            self.spatial.set_carrier(None);
            self.spatial
                .set_ball_in_flight(from, outcome.initial_velocity);
            // Trace execution: pass at launch
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: target,
                            outcome: "launched".to_string(),
                            distance_cm: ((from.0 - to.0).pow(2) + (from.1 - to.1).pow(2)).isqrt(),
                            duration_ticks: 0,
                            delivery_type: if lofted {
                                "aerial_long".to_string()
                            } else {
                                "ground".to_string()
                            },
                            cross: crate::trace::CrossRecord {
                                cross_attempted: cross,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: lofted,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
            // F.4-d: save the opponents the passer did NOT see at launch.
            // The cone filters the interceptor, not the pass target.
            let seen = crate::perception::visible_to(&self.spatial, attacker);
            let unseen: Vec<PlayerId> = opponents
                .iter()
                .copied()
                .filter(|o| !seen.contains(o))
                .collect();
            // A lofted ball goes over the line: nobody on it cuts it out.
            let interceptor = if lofted {
                None
            } else {
                find_interceptor(&self.spatial, &unseen, (from.0, from.1), (to.0, to.1))
            };
            // The kick of a restart is the restart; remember it before
            // `mark_offside_at_pass` takes the mark.
            let restart = self.restart_pass.is_some();
            self.mark_offside_at_pass(ctx, tick, attacker, from.0);
            self.pending = Some(Pending {
                launched: tick,
                interceptor,
                passer: Some(attacker),
                receiver: Some(receiver),
                closest_cm: None,
                shot: None,
                through: at.is_some(),
                cross,
                foot: ctx_pass.foot,
                restart,
                throw_in: scene.throw_in,
                indirect: indirect_free_kick,
                action_id: Some(decision_id.clone()),
            });
            // REC: the Pass event is emitted at landing, in `tick`
            // (resolve_reception), not at launch: `complete` is the
            // reception, not the launch.
        } else if let ChosenAction::Shoot {
            aim_y,
            power,
            contact_height,
        } = chosen
        {
            self.play_shot(
                ctx,
                tick,
                attacker,
                (&opponents, dead_ball),
                (aim_y, power, contact_height),
                None,
                Some(decision_id.clone()),
            );
            if indirect_free_kick {
                if let Some(p) = self.pending.as_mut() {
                    p.indirect = true;
                }
            }
            // Trace execution: shot at launch
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: None,
                            outcome: "launched".to_string(),
                            distance_cm: 0,
                            duration_ticks: 0,
                            delivery_type: "aerial_long".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: true,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
        // Reachable from the carrier's scene only when `ChoiceKind::Duel`
        // is emitted; `build_choice` no longer emits it (a carrier has
        // the ball, the opponent does not; `ball_contested` is false by
        // construction). This branch stays for Plan E (the migration of
        // `resolve_duel` and the aerial family, IDEA-DESIGN-008): when a
        // defender is put in the carrier's scene, the branch becomes
        // reachable again. Removed-by: Plan E. Do not delete without
        // the migration: `resolve_duel` would lose its only caller.
        } else if let ChosenAction::Clear(to) = chosen {
            self.play_clearance(ctx, tick, attacker, to);
            // Trace execution: clearance at launch
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                let (fx, fy, _) = self.spatial.ball_3d();
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: None,
                            outcome: "launched".to_string(),
                            distance_cm: ((fx - to.0).pow(2) + (fy - to.1).pow(2)).isqrt(),
                            duration_ticks: 0,
                            delivery_type: "clearance".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: true,
                                duel_contested: false,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: None,
                            },
                        },
                    });
            }
            self.emit_resolved(
                ctx,
                tick,
                Some(&decision_id),
                crate::trace::ResolutionOutcome::NotApplicable,
            );
        } else if chosen == ChosenAction::Duel {
            // `build_choice` does not emit Duel today (Plan E). When it does,
            // the defender is the nearest opponent the carrier *sees*, not
            // one the engine picks from true positions (ADR-062).
            let defender = {
                let (_, opponents) = self.squads(ctx);
                opponents
                    .players
                    .iter()
                    .filter_map(|q| self.perceived(attacker, q.id).map(|at| (q.id, at)))
                    .min_by_key(|(_, at)| distance_squared(*at, self.spatial.ball()))
                    .map(|(id, _)| id)
            };
            let Some(defender) = defender else {
                return;
            };
            let ctx_duel = ds_orchestrator::DuelContext {
                attacker,
                defender,
                duel_type: ds_orchestrator::DuelType::Ground,
                tackle: ds_calculator::duel::TackleKind::Standing,
                from_behind: false,
                approach_cm_per_tick: 0,
                stakes: (1.0, 1.0, 1.0),
                carrier_on_ball: true,
            };
            let outcome = ctx.hidden.resolve_duel(&ctx_duel);
            let fact = crate::fact::Fact::Contact {
                attacker,
                defender,
                winner: outcome.winner,
            };
            for c in crate::fact::classify(&fact) {
                self.emit_event(ctx, tick, c.actor, c.event_type, c.fields);
            }
            if outcome.winner == defender {
                self.flip_possession();
                self.spatial.set_carrier(Some(defender));
            }
            // Trace execution: duel resolved
            if let Some(trace) = &ctx.trace {
                let side = match self.possession {
                    Possession::Home => "home".to_string(),
                    Possession::Away => "away".to_string(),
                };
                trace
                    .lock()
                    .unwrap()
                    .on_execution(crate::trace::ExecutionRecordV2 {
                        decision_id: decision_id.clone(),
                        action_id: decision_id.clone(),
                        seed: ctx.match_.seed.raw(),
                        tick,
                        actor: attacker,
                        execution: crate::trace::ExecutionRecord {
                            kind: chosen_kind_debug.clone(),
                            receiver: Some(defender),
                            outcome: if outcome.winner == attacker {
                                "won".to_string()
                            } else {
                                "lost".to_string()
                            },
                            distance_cm: 0,
                            duration_ticks: 0,
                            delivery_type: "ground".to_string(),
                            cross: crate::trace::CrossRecord {
                                cross_attempted: false,
                                cross_completed: false,
                            },
                            aerial_duel: crate::trace::AerialDuelRecord {
                                aerial_delivery: false,
                                duel_contested: true,
                                delivery_side: Some(side),
                                duel_won_by_delivery_side: Some(outcome.winner == attacker),
                            },
                        },
                    });
            }
        }
    }

    /// How far the nearest rival is from the point this man is racing to
    /// (SIM 235): the drop point of a high ball, the ball itself on grass.
    fn loose_rival_distance(
        &self,
        observer: PlayerId,
        others: &[PlayerId],
        point: (i32, i32),
    ) -> Option<i64> {
        others
            .iter()
            .filter_map(|q| self.perceived(observer, *q))
            .map(|at| distance_squared(at, point).isqrt())
            .min()
    }

    /// Every player without the ball chooses his own act when his latency
    /// expires (ADR-049): hold his place, press, challenge, go to the ball.
    /// He reads his scene from where he stands; the engine only records the
    /// choice and applies it (`move_agents`, `challenge_carrier`).
    // One pass over the twenty-two, the scene of each built in one place;
    // the scene moves to its own type with the off-ball attack (plan
    // L0-CLOSE step 2).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn decide_off_ball(&mut self, tick: u64, ctx: &mut MatchContext<'_>) {
        let ball = self.spatial.ball();
        let carrier = self.spatial.carrier();
        // A ball nobody has is anyone's to go for (ADR-052 note,
        // 2026-11-14: the first aim of every player is the ball): at rest,
        // rolling, and a pass on its way too, which its receiver goes to
        // meet and anyone may get to first. Its passer does not chase it:
        // nobody receives his own pass. A shot on its way is nobody's.
        // Before, a pass was only its receiver's until a clock (1.5 s) made
        // it anyone's; without the clock the others watched it go (ADR-058).
        let pass_by = self
            .pending
            .as_ref()
            .filter(|p| p.shot.is_none())
            .and_then(|p| p.passer);
        // A ball out of play waiting for its restart is nobody's to go for
        // (SIM 150): its taker is sent to it.
        let ball_loose = carrier.is_none()
            && self.waiting.is_none()
            && self.pending.as_ref().is_none_or(|p| p.shot.is_none());
        // A pass in the air is contested (ADR-042, in the air): the
        // opponent nearest where it comes down goes to meet it, as the
        // receiver does.
        let air_drop = self
            .pending
            .as_ref()
            .filter(|p| p.shot.is_none())
            // Where it comes down to an average man's head (`movement.json`
            // `height_ref`; the literal 180 until SIM 199): the reading of
            // who is nearest, before each man's own.
            .and_then(|_| {
                #[allow(clippy::cast_possible_truncation)]
                let head = ds_calculator::movement::MovementBalance::load()
                    .height_ref_cm
                    .round() as i32;
                self.spatial.drop_point(head)
            });
        let passing_home = self.possession == Possession::Home;
        let meets_pass = self
            .pending
            .as_ref()
            .filter(|p| p.shot.is_none())
            .and_then(|p| p.receiver);
        // A pass rolling on the grass is the receiver's to meet; an opponent
        // goes to cut it out when he gets to its path before him (ADR-052,
        // ADR-058): before, while a pass travelled the other side only held
        // its places, and the old clock made every pass a loose ball after
        // 1.5 s for them to chase.
        // Who could cut it, where he meets it and how far along the ball's
        // path; whether he gets there before the receiver, and before his
        // teammates, each one judges from what he has seen (OI-106: before,
        // from the whole pitch).
        let mut cutters: Vec<(PlayerId, (i32, i32), i64)> = Vec::new();
        let mut receiver_along: Option<(PlayerId, i64)> = None;
        if let Some(r) = meets_pass {
            if let Some(rp) = self.meets_rolling_ball(ctx, r) {
                let ball_now = self.spatial.ball();
                let along = |pt: (i32, i32)| distance_squared(ball_now, pt);
                receiver_along = Some((r, along(rp)));
                let defenders = if passing_home {
                    &ctx.match_.away
                } else {
                    &ctx.match_.home
                };
                let ids: Vec<PlayerId> = defenders.players.iter().map(|p| p.id).collect();
                for id in ids {
                    if let Some(mp) = self.meets_rolling_ball(ctx, id) {
                        cutters.push((id, mp, along(mp)));
                    }
                }
                cutters.sort_by_key(|c| (c.2, c.0));
            }
        }
        // SIM 192: the man a pass goes to and where he meets it: on the
        // ground where his run meets its path, in the air where it comes
        // down, else where he stands. Not on a restart: a pass from a dead
        // ball is still a pass, but the scene is the restart's.
        let coming: Option<(PlayerId, (i32, i32))> = if carrier.is_none() {
            meets_pass.and_then(|r| {
                self.meets_rolling_ball(ctx, r)
                    .or(air_drop)
                    .or_else(|| self.spatial.agent(r).map(|a| a.position))
                    .map(|at| (r, at))
            })
        } else {
            None
        };
        // How long until the pass reaches its man, ticks: the ball's way to
        // where he meets it at its speed now (0 with the ball at a foot).
        let ahead_ticks = coming.map_or(0, |(_, at)| {
            let (vx, vy, _) = self.spatial.ball_velocity();
            let speed = (i64::from(vx).pow(2) + i64::from(vy).pow(2)).isqrt().max(1);
            i32::try_from(distance_squared(self.spatial.ball(), at).isqrt() / speed).unwrap_or(0)
        });
        let duel = ctx.hidden.duel_balance();
        // Within a slide's reach he may go in; how is chosen at the contact
        // (ADR-042, amended).
        let slide_reach = duel.slide_reach_cm();
        let off = ctx.hidden.offball_balance();
        let (length, width) = pitch_cm(ctx);
        for (squad, other, home) in [
            (&ctx.match_.home, &ctx.match_.away, true),
            (&ctx.match_.away, &ctx.match_.home, false),
        ] {
            let carrier_opponent = carrier.filter(|c| other.players.iter().any(|p| p.id == *c));
            // With a teammate on the ball (ADR-051, "without the ball"):
            // the carrier, the opponents' last outfield defender's line and
            // the goal this side attacks.
            let carrier_mate = carrier
                .filter(|c| squad.players.iter().any(|p| p.id == *c))
                .and_then(|c| self.spatial.agent(c))
                .map(|a| a.position);
            let mut held: Vec<(PlayerId, (i32, i32))> = Vec::new();
            // Collect offer data to insert after scene construction (avoids borrow conflict)
            let mut pending_offers: Vec<(PlayerId, String, (i32, i32))> = Vec::new();
            let mut view = TeamView::new(&self.spatial, other, home, length, carrier, ahead_ticks);
            view.mate_carrier = carrier_mate;
            view.ours = squad
                .players
                .iter()
                .filter_map(|p| self.spatial.agent(p.id))
                .map(|a| a.position)
                .collect();
            view.ours_vel = squad
                .players
                .iter()
                .filter_map(|p| self.spatial.agent(p.id))
                .map(|a| (i32::from(a.velocity.0), i32::from(a.velocity.1)))
                .collect();
            view.ground_keep = f64::from(self.spatial.ground_friction_milli()) / 1000.0;
            view.mate_pressing = squad.players.iter().any(|p| {
                matches!(
                    self.spatial.act(p.id),
                    Some(
                        ds_orchestrator::OffBallAct::Press | ds_orchestrator::OffBallAct::Challenge
                    )
                )
            });
            let carrier_pos = carrier_opponent
                .and_then(|c| self.spatial.agent(c))
                .map(|a| a.position);
            let keeper_id = Some(self.spatial.goalkeeper(home));
            for p in &squad.players {
                let id = p.id;
                let Some(me) = self.spatial.agent(id).map(|a| a.position) else {
                    continue;
                };
                // SIM 192: a pass on its way, read by every man who sees the
                // one it goes to (or is him): the receiver where he meets
                // it is the carrier to come, for both sides.
                let sees_coming =
                    coming.filter(|(r, _)| *r == id || self.perceived(id, *r).is_some());
                // DD-113: the recognition tick belongs to this man, not to
                // the bare act: keep the identity of the carrier to come.
                let coming_opponent = sees_coming
                    .filter(|(r, _)| other.players.iter().any(|q| q.id == *r))
                    .map(|(r, _)| r);
                let to_come_mate = sees_coming
                    .filter(|(r, _)| squad.players.iter().any(|q| q.id == *r))
                    .map(|(_, at)| at);
                let to_come_opp = sees_coming
                    .filter(|(r, _)| other.players.iter().any(|q| q.id == *r))
                    .map(|(_, at)| at);
                let carrier_to_come = to_come_mate.is_some() || to_come_opp.is_some();
                let carrier_pos = carrier_pos.or(to_come_opp);
                let carrier_mate = carrier_mate.or(to_come_mate);
                // Whoever was running at a loose ball and finds an opponent
                // with it within his reach chooses at once: the scene has
                // changed, he does not wait for his next turn. The how —
                // press, go in, or hold — is still his reading (SIM 169).
                let arrived = matches!(
                    self.spatial.act(id),
                    Some(
                        ds_orchestrator::OffBallAct::Press | ds_orchestrator::OffBallAct::GoToBall
                    )
                ) && self.challenges.get(&id).is_none_or(|t| tick >= *t)
                    && carrier_pos.is_some_and(|c| {
                        distance_squared(me, c) <= i64::from(duel.reach_cm).pow(2)
                    });
                let keeper = Some(id) == keeper_id;
                // Where a ball in the air comes down, read by both sides
                // (ADR-081, SIM 164: C). The kicker's side reads its own
                // lofted ball too — nobody meets his own pass (SIM 148), but
                // the men around him do. A ball nobody plays to is anyone's
                // where it comes down (a clearance, a goal kick, a header
                // away). The keeper reads the flight, not the ball's now.
                let against = air_drop.or_else(|| {
                    // To his own head (SIM 199).
                    let own_head = crate::spatial::head_of(&self.bodies, id);
                    ball_loose
                        .then(|| self.spatial.drop_point(own_head))
                        .flatten()
                });
                let drop_in_box =
                    against.is_some_and(|d| in_keeper_box(d, home, (length, width), &off));
                // Courage (ADR-057, OI-109): he goes up for a high ball where a
                // heavier man he has seen can reach it only if his courage is
                // at least that man's share of their two weights; against a
                // man no heavier than him he always goes.
                let my_weight = self.bodies.get(&id).map_or(0.0, |b| b.weight_kg);
                let brave = against.is_none_or(|d| {
                    other
                        .players
                        .iter()
                        .filter_map(|q| self.perceived(id, q.id).map(|at| (q.id, at)))
                        .filter(|(_, at)| {
                            distance_squared(*at, d) <= i64::from(duel.reach_cm).pow(2)
                        })
                        .filter_map(|(q, _)| self.bodies.get(&q).map(|b| b.weight_kg))
                        .all(|w| ctx.hidden.goes_up_against(id, my_weight, w))
                });
                // The keeper comes for a ball falling in his area if he
                // believes he gets there before the nearest opponent he has
                // seen (OI-102, SIM 149: his pace, against the pace and
                // reaction he believes theirs; the race of a ball nobody
                // has). Before, he came for every one, and an attacker who
                // got there first headed it into an empty goal.
                let keeper_first = keeper
                    && drop_in_box
                    && against.is_some_and(|d| {
                        #[allow(clippy::cast_precision_loss)] // cm on a pitch
                        let rival = other
                            .players
                            .iter()
                            .filter_map(|q| self.perceived(id, q.id))
                            .map(|at| distance_squared(at, d).isqrt() as f64)
                            .fold(f64::INFINITY, f64::min);
                        #[allow(clippy::cast_precision_loss)]
                        let mine = distance_squared(me, d).isqrt() as f64;
                        // His call (code audit B2: the engine made it).
                        ctx.hidden.keeper_comes_for(
                            id,
                            (mine, rival),
                            self.bodies.get(&id).map_or(0.0, |b| b.fatigue),
                        )
                    });
                let contests = |rank0: bool| keeper_first || (!keeper && rank0 && brave);
                let rank_drop = against.map(|d| {
                    let mine = distance_squared(me, d);
                    squad
                        .players
                        .iter()
                        .filter(|q| q.id != id && Some(q.id) != keeper_id)
                        .filter_map(|q| self.perceived(id, q.id))
                        .all(|at| distance_squared(at, d) >= mine)
                });
                // A pass played to him changes his scene too: he goes to
                // meet it at once, unless he already is; so does a ball in
                // the air he is the one to contest. DD-134 (SIM 260): so does
                // a pass of theirs he is the first of his side to cut, once he
                // has seen it struck: after the reaction every player believes
                // of the others (`thought.json` `believed_reaction_ticks`), so
                // that the man the passer imagines and the man on the pitch
                // are one (ADR-052). Before, he cut it only when his own
                // decision time came round (0,7-3 s), and a defender beside
                // the lane watched the ball roll past him.
                let reacted = self.pending.as_ref().is_some_and(|p| {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let react = ds_calculator::thought::ThoughtBalance::load()
                        .believed_reaction_ticks
                        .round() as u64;
                    tick >= p.launched.saturating_add(react)
                });
                let cuts_first = reacted
                    && cut_target(&cutters, receiver_along, id, |o| {
                        self.perceived(id, o).is_some()
                    })
                    .is_some_and(|(_, ahead)| ahead == 0);
                let called =
                    (meets_pass == Some(id) || rank_drop.is_some_and(contests) || cuts_first)
                        && self.spatial.act(id) != Some(ds_orchestrator::OffBallAct::GoToBall);
                if Some(id) == carrier
                    || (!arrived && !called && self.offball_due.get(&id).is_some_and(|t| tick < *t))
                {
                    continue;
                }
                // How many outfield teammates he sees closer than him (the
                // passer of a pass on its way is not one of them: it is not
                // his to take).
                let rank = |target: (i32, i32)| {
                    let mine = distance_squared(me, target);
                    u32::try_from(
                        squad
                            .players
                            .iter()
                            .filter(|q| {
                                q.id != id && Some(q.id) != keeper_id && Some(q.id) != pass_by
                            })
                            .filter_map(|q| self.perceived(id, q.id))
                            .filter(|at| distance_squared(*at, target) < mine)
                            .count(),
                    )
                    .unwrap_or(u32::MAX)
                };
                // SIM 191: the share of a target his nearer teammates leave
                // him, from where he sees them (the same men `rank` counts).
                let left = |target: (i32, i32)| {
                    let mine = distance_squared(me, target);
                    let nearer: Vec<i64> = squad
                        .players
                        .iter()
                        .filter(|q| q.id != id && Some(q.id) != keeper_id && Some(q.id) != pass_by)
                        .filter_map(|q| self.perceived(id, q.id))
                        .map(|at| distance_squared(at, target))
                        .filter(|d| *d < mine)
                        .map(i64::isqrt)
                        .collect();
                    ds_orchestrator::offball::left_by_nearer(&nearer)
                };
                let to_carrier = carrier_pos.map(|c| distance_squared(me, c).isqrt());
                let ball_in_own_box = in_keeper_box(ball, home, (length, width), &off);
                let sees_ball =
                    crate::perception::perceived_ball(&self.spatial, id, ball).is_some();
                // Out of possession, the space he closes in his zone
                // (ADR-071 §5, SIM 154): the shape stays as the zone he
                // starts from, the keeper keeps his own place.
                let anchor = self
                    .spatial
                    .block_target(id, ball, false, false)
                    .unwrap_or(me);
                // Strato 3: the same reading drives where he closes a space
                // without the ball (ADR-071 §5, emendamento 2026-11-19) and
                // where he offers with it. One man, one reading, two acts.
                // The actor fills in his own reading (ADR-112).
                let closed = (carrier_pos.is_some() && !keeper).then(|| {
                    ctx.hidden.choose_closed_place(
                        id,
                        &view.closed_place_scene(
                            (me, anchor),
                            (length, width),
                            self.bodies.get(&id).map_or(0.0, |b| b.fatigue),
                        ),
                    )
                });
                let partner_intesa = if ball_loose {
                    let nearest_mate = squad
                        .players
                        .iter()
                        .filter(|q| q.id != id && Some(q.id) != keeper_id)
                        .filter_map(|q| self.spatial.agent(q.id).map(|a| (q.id, a.position)))
                        .min_by_key(|(_, p)| distance_squared(*p, ball))
                        .map(|(pid, _)| pid);
                    nearest_mate
                        .and_then(|pid| self.intesa.get(&(id, pid)).copied())
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
                let scene = ds_orchestrator::OffBallScene {
                    target_id: carrier_opponent.or(coming_opponent),
                    actor: id,
                    // His own task first; else what the team's orders ask
                    // (ADR-070).
                    asked: self.spatial.asked(id, carrier_mate.is_some()).or_else(|| {
                        self.spatial
                            .team_asked(id, carrier_mate.is_some(), carrier_pos.map(rank))
                    }),
                    place: if keeper {
                        ds_orchestrator::Place::Keeper {
                            // A pass meant for him is his to meet, wherever
                            // it comes from.
                            ball_in_area: ball_in_own_box || meets_pass == Some(id) || drop_in_box,
                        }
                    } else {
                        ds_orchestrator::Place::Outfield
                    },
                    loose_ball: against.map_or_else(
                        || {
                            // The keeper comes for their pass rolling into
                            // his area, as for a loose ball (plan L0-CLOSE
                            // 11): before, it was only its receiver's, and it
                            // rolled past them into his goal.
                            let sweep = keeper
                                && ball_in_own_box
                                && sees_ball
                                && meets_pass.is_some()
                                && home != passing_home;
                            let cut = cut_target(&cutters, receiver_along, id, |o| {
                                self.perceived(id, o).is_some()
                            })
                            .map(|(at, ahead)| {
                                ds_orchestrator::Target {
                                    distance_cm: distance_squared(me, at).isqrt(),
                                    rank: ahead,
                                    left: left(at),
                                }
                            });
                            cut.or_else(|| {
                                ((ball_loose && sees_ball && Some(id) != pass_by)
                                    || meets_pass == Some(id)
                                    || sweep)
                                    .then(|| ds_orchestrator::Target {
                                        distance_cm: distance_squared(me, ball).isqrt(),
                                        // A pass played to him is his to
                                        // meet first, however near the ball
                                        // his teammates are (OI-98: a keeper
                                        // ranked behind them held his place
                                        // and the back pass ran past him).
                                        rank: rank_to_meet(meets_pass == Some(id), rank(ball)),
                                        left: left(ball),
                                    })
                            })
                        },
                        |d| {
                            // OI-102: on every high ball the second man also
                            // contests, on either side (ADR-081, SIM 164: C).
                            // His target keeps his real rank, so the race and
                            // game-reading in `goes_for_loose_ball` decide
                            // whether he can actually get there — the reach
                            // test ADR-077 only stated in words. Rank 0 (the
                            // keeper coming out) still goes unconditionally.
                            contests(rank(d) <= 1).then(|| ds_orchestrator::Target {
                                distance_cm: distance_squared(me, d).isqrt(),
                                rank: if keeper { 0 } else { rank(d) },
                                left: if keeper { 1.0 } else { left(d) },
                            })
                        },
                    ),
                    // SIM 235: the rival is measured at the same point as
                    // his own target — the drop point of a high ball, the
                    // ball itself on the ground. Before, the two distances
                    // were to different places and the second man stayed.
                    loose_rival_cm: self.loose_rival_distance(
                        id,
                        &(other.players.iter().map(|p| p.id).collect::<Vec<_>>()),
                        against.unwrap_or(ball),
                    ),
                    carrier: carrier_pos
                        .zip(to_carrier)
                        .map(|(c, d)| ds_orchestrator::Target {
                            distance_cm: d,
                            rank: rank(c),
                            left: left(c),
                        }),
                    carrier_in_reach: !carrier_to_come
                        && to_carrier.is_some_and(|d| d <= slide_reach),
                    with_mate: carrier_mate.map(|c| {
                        let zone = self
                            .spatial
                            .block_target(id, ball, true, false)
                            .unwrap_or(me);
                        // The place he holds, chosen from his zone (ADR-071).
                        let place = if keeper {
                            zone
                        } else {
                            ctx.hidden.choose_offer_place(
                                id,
                                &view.offer_place_scene(
                                    (me, zone),
                                    (c, ball),
                                    self.spatial.back_line(id, ball),
                                    off.onside_margin_cm,
                                    (length, width),
                                    // Strato 3: how well this man knows his
                                    // teammates; drives the complementary
                                    // movement (predicted positions).
                                    {
                                        let mut sum = 0.0;
                                        let mut n = 0u32;
                                        for q in &squad.players {
                                            if q.id != id {
                                                if let Some(v) = self.intesa.get(&(id, q.id)) {
                                                    sum += v;
                                                    n += 1;
                                                }
                                            }
                                        }
                                        if n > 0 { sum / f64::from(n) } else { 0.5 }
                                    },
                                ),
                            )
                        };
                        held.push((id, place));
                        // Record offer data for later insertion to avoid borrow conflict
                        if !keeper {
                            let offer_id = crate::trace::decision_id(
                                ctx.match_.seed.raw(),
                                self.possession_ticks_seq,
                                tick,
                                id,
                            );
                            pending_offers.push((id, offer_id, place));
                        }
                        view.mate_ball((me, place), c, &off, (length, width))
                    }),
                    to_mark: carrier_pos.and_then(|_| view.man_to_mark(me)).map(|m| {
                        ds_orchestrator::Target {
                            distance_cm: distance_squared(me, m).isqrt(),
                            rank: rank(m),
                            left: left(m),
                        }
                    }),
                    threats: carrier_pos.map(|c| {
                        let held = closed.unwrap_or(anchor);
                        ds_orchestrator::threats(&ds_orchestrator::ThreatFacts {
                            me,
                            carrier: c,
                            man: view.man_to_mark(me),
                            held,
                            held_marker: view.marker(held),
                            cover: view
                                .mate_pressing
                                .then(|| view.cover_point(&off, (length, width)))
                                .flatten(),
                            lane: view.lane_point(me, &off, (length, width)),
                            home,
                            length,
                            width,
                            opponents: view.opponents.clone(),
                            ours: view.ours.clone(),
                            ground_keep: view.ground_keep,
                        })
                    }),
                    partner_intesa,
                    // A restart is a phase every player recognises from the
                    // ball being held for the kick (Laws 13-17): it is not an
                    // order to press or to hold, only what he perceives. The
                    // choice in `choose_off_ball` follows from it.
                    dead_ball: self.restart_pass.is_some(),
                    carrier_to_come,
                };
                // Insert active offers from pending_offers to avoid borrow conflict
                for (pid, offer_id, place) in std::mem::take(&mut pending_offers) {
                    self.active_offers.insert(pid, (offer_id, place));
                }
                if let Some(place) = closed {
                    held.push((id, place));
                }
                for (who, place) in std::mem::take(&mut held) {
                    self.spatial.set_hold_at(who, Some(place));
                }
                let (act, available_at) = ctx.hidden.choose_off_ball(&scene, tick);
                if available_at > tick {
                    // The second man's phrase is not in his read yet: he
                    // keeps the act he already had and reads again when it
                    // is (ADR-099 Form B). The +1 is before the choice, not
                    // a second wait after it.
                    self.offball_due.insert(id, available_at);
                    continue;
                }
                self.spatial.set_act(id, act);
                if let Some(t) = view.act_target(act, me, &off, (length, width)) {
                    self.spatial.set_act_target(id, t);
                }
                let wait = self.decision_time(ctx, id, other);
                self.offball_due.insert(id, tick.saturating_add(wait));
            }
        }
    }

    /// The two scene terms for the latency formula (ADR-044 §6).
    ///
    /// `crowding` is the number of opponents within `CROWD_RADIUS_CM` of
    /// the actor, saturated at `CROWD_MAX` and normalised to `[0, 1]`.
    /// `nearest_threat` is the distance to the nearest opponent, normalised
    /// so that `0.0` means at the actor's feet and `1.0` means at
    /// `THREAT_RADIUS_CM` or beyond. Both are geometric and deterministic;
    /// no die, no latent.
    /// How long `id` takes to choose again, in ticks, read in his scene
    /// against `opponents` (ADR-044 §6).
    pub(crate) fn decision_time(
        &self,
        ctx: &mut MatchContext<'_>,
        id: PlayerId,
        opponents: &ds_model::Squad,
    ) -> u64 {
        let ids: Vec<PlayerId> = opponents.players.iter().map(|q| q.id).collect();
        let (crowding, nearest_threat) = self.latency_scene(id, &ids);
        ctx.hidden
            .resolve_latency(&ds_orchestrator::LatencyContext {
                player: id,
                crowding,
                nearest_threat,
                fatigue: self
                    .bodies
                    .get(&id)
                    .map_or(0.0, crate::spatial::PlayerBody::mind_fatigue),
                ticks_to_scan: 0,
            })
            .ticks
    }

    /// The pressure on a kick: the nearest opponent who is not in goal.
    /// Law 3 (SIM 232): the gloves are the fact, not the squad's first slot;
    /// after a send-off in play that slot is an outfield man who does press.
    /// A dead ball is kicked unchallenged (Laws 13-14).
    pub(crate) fn kick_pressure_on(
        &self,
        ctx: &MatchContext<'_>,
        opponents: &[PlayerId],
        at: (i32, i32),
        dead_ball: bool,
    ) -> i64 {
        if dead_ball {
            return 0;
        }
        let keeper = Some(self.spatial.goalkeeper(self.possession == Possession::Away));
        let r = ctx
            .hidden
            .shot_choice_balance()
            .kick_pressure_radius_cm
            .max(1);
        opponents
            .iter()
            .filter(|o| Some(**o) != keeper)
            .filter_map(|o| {
                self.spatial
                    .agent(*o)
                    .map(|a| distance_squared(a.position, at).isqrt())
            })
            .min()
            .map_or(0, |d| (r - d).max(0) * 100 / r)
    }

    /// The shot (ADR-051, the family "the kick"): from his feet, at the
    /// goal he attacks, with the pressure on him and his run. `run`, when
    /// given, is the speed of the ball he strikes first time (ADR-064),
    /// which spoils the contact as his own run does.
    #[allow(clippy::too_many_lines)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn play_shot(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        attacker: PlayerId,
        (opponents, dead_ball): (&[PlayerId], bool),
        (aim_y, power, contact_height): (f64, f64, f64),
        run: Option<f64>,
        action_id: Option<String>,
    ) {
        let from = match self.spatial.agent(attacker) {
            Some(a) => (a.position.0, a.position.1, 0),
            None => self.spatial.ball_3d(),
        };
        let to = match self.possession {
            Possession::Home => (
                pitch_cm(ctx).0,
                pitch_cm(ctx).1 / 2,
                self.obstacle_balance.goal_height_cm,
            ),
            Possession::Away => (0, pitch_cm(ctx).1 / 2, self.obstacle_balance.goal_height_cm),
        };
        // Difficulty: the same pressure the shooter reckoned with (SIM 232),
        // 0 cm -> 100, the radius -> 0. His penalty is not under pressure.
        let difficulty =
            i32::try_from(self.kick_pressure_on(ctx, opponents, (from.0, from.1), dead_ball))
                .unwrap_or(0);
        let ctx_shot = ds_orchestrator::ShotContext {
            shooter: attacker,
            foot: self.spatial.ball_foot(),
            from,
            to,
            difficulty,
            aim_y,
            power,
            contact_height,
            momentum_y: self
                .spatial
                .agent(attacker)
                .map_or(0, |a| i32::from(a.velocity.1)),
            gravity_cm_per_tick2: self.spatial.gravity_cm_per_tick2(),
            air_friction_milli: self.spatial.air_friction_milli(),
            gait: self
                .spatial
                .agent(attacker)
                .map_or(0.5, |a| f64::from(a.gait_milli) / 1000.0),
            run_cm_per_tick: run.unwrap_or_else(|| {
                self.spatial.agent(attacker).map_or(0.0, |a| {
                    dmath::hypot(f64::from(a.velocity.0), f64::from(a.velocity.1))
                })
            }),
            across: self.spatial.agent(attacker).map_or(0.0, |a| {
                let (vx, vy) = (f64::from(a.velocity.0), f64::from(a.velocity.1));
                let (sx, sy) = (f64::from(to.0 - from.0), aim_y - f64::from(from.1));
                let (v, s) = (dmath::hypot(vx, vy), dmath::hypot(sx, sy));
                if v < 1.0 || s < 1.0 {
                    0.0
                } else {
                    (vx.mul_add(sy, -(vy * sx)) / (v * s)).abs()
                }
            }),
            fatigue: self
                .bodies
                .get(&attacker)
                .map_or(0.0, crate::spatial::PlayerBody::mind_fatigue),
            is_header: false,
        };
        let outcome = ctx.hidden.resolve_shot(&ctx_shot);
        // F.3-b3: carrier released, ball flies. Goal (or Save) is
        // emitted at the crossing tick by `check_shot_crossing`, not
        // at launch: the goal is geometric, the crossing, not the strike's intent.
        self.spatial.set_carrier(None);
        self.spatial
            .set_ball_in_flight(from, outcome.initial_velocity);
        self.spatial.struck_shot();
        let fact = crate::fact::Fact::Trajectory {
            actor: attacker,
            kind: crate::fact::TrajectoryKind::Shot {
                on_target: outcome.on_target,
                from,
                to: outcome.to,
                initial_velocity: outcome.initial_velocity,
                shot_type: outcome.shot_type,
            },
        };
        let foot = super::technique::foot_name(ctx_shot.foot);
        for mut c in crate::fact::classify(&fact) {
            if c.event_type == EventType::Shot {
                c.fields["foot"] = foot.into();
            }
            self.emit_event(ctx, tick, c.actor, c.event_type, c.fields);
        }
        match self.possession {
            Possession::Home => {
                self.shots.0 += 1;
            }
            Possession::Away => {
                self.shots.1 += 1;
            }
        }
        // Law 11: a shot is a teammate playing the ball too; who is offside
        // then and plays the rebound off the keeper or the woodwork is
        // penalised (SIM 203, T21: before, only a pass marked anyone).
        self.mark_offside_at_pass(ctx, tick, attacker, from.0);
        self.pending = Some(Pending {
            launched: tick,
            interceptor: None,
            passer: None,
            receiver: None,
            closest_cm: None,
            through: false,
            cross: false,
            foot: None,
            restart: false,
            throw_in: false,
            indirect: false,
            action_id,
            shot: Some(ShotPending {
                attacker,
                struck: tick,
                from,
            }),
        });
    }

    pub(crate) fn latency_scene(&self, actor: PlayerId, opponents: &[PlayerId]) -> (f64, f64) {
        let Some(actor_pos) = self.spatial.agent(actor).map(|a| a.position) else {
            return (0.0, 0.0);
        };
        let mut crowd_count: u32 = 0;
        let mut nearest_sq: i64 = i64::MAX;
        for &opp in opponents {
            // The duration of the chain is read from what he perceives
            // (ADR-044 §6, ADR-062): an opponent he never saw does not slow
            // him down.
            let Some(op) = self.perceived(actor, opp) else {
                continue;
            };
            let dx = i64::from(op.0 - actor_pos.0);
            let dy = i64::from(op.1 - actor_pos.1);
            let d_sq = dx * dx + dy * dy;
            if d_sq < nearest_sq {
                nearest_sq = d_sq;
            }
            let r = i64::from(CROWD_RADIUS_CM);
            if d_sq <= r * r {
                crowd_count += 1;
            }
        }
        let crowd_norm = f64::from(crowd_count.min(CROWD_MAX)) / f64::from(CROWD_MAX);
        // `nearest_sq` is i64::MAX when there are no opponents: threat 0.
        #[allow(clippy::cast_precision_loss)]
        let nearest_cm = if nearest_sq == i64::MAX {
            f64::MAX
        } else {
            #[allow(clippy::cast_precision_loss)]
            {
                (nearest_sq as f64).sqrt()
            }
        };
        let threat = (1.0 - nearest_cm / THREAT_RADIUS_CM).clamp(0.0, 1.0);
        (crowd_norm, threat)
    }

    /// Emits `RelationEnterExit` when an opponent enters (or exits) the
    /// coverage of the carrier (MD-04). Coverage is "opponent within
    /// `pressure_radius_cm` of the ball": a geometric relation, not a
    /// per-tick event. Hysteresis: the opponent stays in coverage until
    /// `pressure_exit_milli` (1.3x) of that radius. The narrator classifies
    /// the enter fact as `Pressure` (T1); the engine emits the fact, not
    /// the event. Exits are silent (no event emitted).
    pub(crate) fn update_coverage(&mut self, ctx: &mut MatchContext<'_>, tick: u64) {
        // Loaded once (it was parsed from JSON at every tick). An opponent
        // presses within the radius, and keeps pressing until he is
        // `pressure_exit_milli` of it away: without the hysteresis an
        // opponent on the edge "entered" again every tick.
        let p = self.pressure_balance;
        let r = i64::from(p.pressure_radius_cm);
        let threshold_sq = r * r;
        let exit = r * i64::from(p.pressure_exit_milli) / 1000;
        let exit_sq = exit * exit;
        let ball = self.spatial.ball();
        // Pressure is on a carrier: a ball in flight or loose is pressed by
        // nobody. Before `SIM_VERSION` 50 every opponent the ball flew past
        // "pressed" it; with passes at their real speed that was 2,000
        // Pressure events a match.
        // Preserve coverage while the carrier is absent (a pass in flight,
        // a loose ball). It is kept until a carrier returns and the
        // possession flip clears it: no time limit on the interruption.
        let Some(carrier) = self.spatial.carrier() else {
            // Keep the existing coverage; it will be diffed against the
            // fresh set when a carrier next appears. If the same carrier
            // returns, no spurious enters are emitted; the diff reflects
            // the opponents still near the ball at that moment.
            return;
        };

        // Compute the current coverage set (immutable phase).
        let current: BTreeSet<PlayerId> = {
            let (_, opp) = self.squads(ctx);
            let mut set: BTreeSet<PlayerId> = BTreeSet::new();
            for p in &opp.players {
                if let Some(a) = self.spatial.agent(p.id) {
                    let d = distance_squared(a.position, ball);
                    if d <= threshold_sq || (self.coverage.contains(&p.id) && d <= exit_sq) {
                        set.insert(p.id);
                    }
                }
            }
            set
        };

        // Possession flipped: the previous coverage referred to the other
        // team, discard it (do not emit enters against a stale reference).
        if self.possession != self.coverage_possession {
            self.coverage.clear();
            self.coverage_possession = self.possession;
        }

        // Diff after the flip handling, so a possession change starts from
        // an empty reference and every current member is an enter.
        let enters: Vec<PlayerId> = current.difference(&self.coverage).copied().collect();

        for opponent in enters {
            let fact = crate::fact::Fact::RelationEnterExit {
                carrier,
                opponent,
                entered: true,
            };
            for c in crate::fact::classify(&fact) {
                self.emit_event(ctx, tick, c.actor, c.event_type, c.fields);
            }
        }

        self.coverage = current;
    }
}

#[cfg(test)]
mod tests {
    use ds_match_api::MatchPlugin;
    use ds_orchestrator::{GroundTruth, OffBallAct};
    use ds_stats::EventChain;

    use super::*;

    #[test]
    fn the_plugin_has_its_card() {
        assert!(super::Thought.card().is_valid());
        assert_eq!(super::Thought.card().name, "thought");
    }

    /// Law 3 twin (DD-105/SIM 232): the kicker and both opponents stand in
    /// the same places; only the man holding the gloves changes. Pressure
    /// follows the gloves, not the first entry of the squad.
    #[test]
    fn the_kicking_pressure_follows_the_gloves_not_the_slot() {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let kicker = m.home.players[6].id;
        let far = m.away.players[0].id;
        let near = m.away.players[1].id;
        let length = i32::from(m.pitch.length_m) * 100;
        let centre = i32::from(m.pitch.width_m) * 100 / 2;
        let at = (length / 2, centre);
        let pressure = |gloves_to_near: bool| {
            let mut hidden = GroundTruth::for_match(42, &m);
            let mut chain = EventChain::new();
            let ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: crate::context::MatchConfig::default(),
            };
            let mut s = MatchState::new(&m);
            s.possession = Possession::Home;
            s.spatial.set_position(kicker, at);
            s.spatial.set_position(far, (length, centre));
            s.spatial.set_position(near, (at.0 - 120, at.1));
            if gloves_to_near {
                s.spatial.give_gloves(false, near);
            }
            s.kick_pressure_on(&ctx, &[far, near], at, false)
        };
        assert_ne!(
            pressure(false),
            pressure(true),
            "the same kicker met different pressure only because the gloves moved"
        );
    }

    /// SIM 235: the rival is measured at the point this man races to. The
    /// ball is now near the rival but the high ball comes down far away.
    #[test]
    fn the_rival_is_measured_at_the_drop_point_not_at_the_ball() {
        use crate::plugins::key;
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let mut s = MatchState::new(&m);
        let me = m.away.players[6].id;
        let rival = m.home.players[7].id;
        s.perception
            .memory
            .see(&[(key(me), (7133, 3400), 270), (key(rival), (5100, 3400), 0)]);
        let at_ball = s
            .loose_rival_distance(me, &[rival], (5000, 3400))
            .expect("the rival is in sight");
        let at_drop = s
            .loose_rival_distance(me, &[rival], (6933, 3400))
            .expect("the rival is in sight");
        assert!(
            at_drop > at_ball,
            "the rival is far from where the ball comes down: {at_drop} vs {at_ball}"
        );
    }

    /// DD-111: the second man's *choice*, through `decide_off_ball`, not just
    /// the helper. The rival is by the ball while a high ball comes down far
    /// away; moving only that rival to the drop point makes the same man hold
    /// his place. With the rival measured at the ball (before SIM 235) both
    /// scenes gave `Hold`.
    #[test]
    fn a_second_man_goes_where_the_rival_is_far_from_the_drop_point() {
        use crate::context::{MatchConfig, MatchContext};
        use crate::plugins::key;
        use crate::state::{MatchState, Pending, Possession};

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let mut probe = GroundTruth::for_match(42, &m);
        // The second reader needs game reading above the middle: rank 0 goes
        // whatever the race says, so rank 1 is the one this DD is about.
        let ids: Vec<_> = m.away.players.iter().skip(1).map(|p| p.id).collect();
        let me = ids
            .iter()
            .copied()
            .find(|id| {
                probe
                    .characteristic(*id, "game_reading")
                    .is_some_and(|v| v > 0.5)
            })
            .expect("a man who reads the second ball");
        let mate = ids.iter().copied().find(|id| *id != me).expect("a mate");
        let receiver = ids
            .iter()
            .copied()
            .find(|id| *id != me && *id != mate)
            .expect("the receiver");
        let rival = m.home.players[6].id;
        let tick = 10_000;
        // A low, rising strike: the ball is far from where it comes down.
        let mut initial = MatchState::new(&m);
        initial.spatial.set_carrier(None);
        initial
            .spatial
            .set_ball_in_flight((3000, 3400, 200), (150, 0, 80));
        let drop = initial.spatial.drop_point(180).expect("a high ball");
        assert!(
            drop.0 > 4500,
            "the drop point is far from the ball: {drop:?}"
        );
        let scene = |rival_x: i32| {
            let mut hidden = GroundTruth::for_match(42, &m);
            let mut chain = EventChain::new();
            let mut ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: MatchConfig::default(),
            };
            let mut s = MatchState::new(&m);
            s.possession = Possession::Away;
            s.spatial.set_carrier(None);
            s.spatial
                .set_ball_in_flight((3000, 3400, 200), (150, 0, 80));
            let me_at = (drop.0 + 1800, drop.1);
            let mate_at = (drop.0 + 900, drop.1);
            let rival_at = (rival_x, drop.1);
            s.spatial.set_position(me, me_at);
            s.spatial.set_position(mate, mate_at);
            s.spatial.set_position(receiver, (drop.0 + 3000, drop.1));
            s.spatial.set_position(rival, rival_at);
            s.pending = Some(Pending {
                launched: tick,
                shot: None,
                interceptor: None,
                passer: None,
                receiver: Some(receiver),
                closest_cm: None,
                through: false,
                cross: false,
                foot: None,
                restart: false,
                throw_in: false,
                indirect: false,
                action_id: None,
            });
            // He has seen the nearer mate and the rival where they stand;
            // the receiver is out of his cone. All twenty-two still decide
            // from the same ADR-062 memory the match plugin fills.
            s.perception.memory.see(&[
                (key(me), me_at, 270),
                (key(mate), mate_at, 0),
                (key(rival), rival_at, 0),
            ]);
            // He has just met these mates: the baseline trust would make him
            // yield the ball, and the race in this twin would not be read.
            for p in &m.away.players {
                if p.id != me {
                    s.intesa.insert((me, p.id), 0.0);
                }
            }
            assert_eq!(s.perceived(me, rival), Some(rival_at));
            s.decide_off_ball(tick, &mut ctx);
            // A second man's phrase is available a tick after he first reads
            // it (ADR-099 Form B).
            s.decide_off_ball(tick + 1, &mut ctx);
            s.spatial.act(me)
        };
        let by_ball = scene(3100); // by the ball, over 2000 cm from the drop
        let by_drop = scene(drop.0 + 400); // by the drop point, far from the ball
        assert_eq!(
            by_ball,
            Some(OffBallAct::GoToBall),
            "the rival is near the ball, not where it comes down: {drop:?}"
        );
        assert_eq!(
            by_drop,
            Some(OffBallAct::Hold),
            "the rival is at the drop point: {drop:?}"
        );
    }

    /// Twin (DD-134, SIM 260): a ground pass of theirs is struck past a
    /// defender beside its lane, the first of his side to reach it. The
    /// same scene twice; only his own decision clock changes, due now or
    /// due in ten seconds. Once he has seen it struck (the believed
    /// reaction, 0,3 s) he goes to cut it in both. Before, with his clock
    /// still running he held what he was doing, and the pass rolled past
    /// him.
    #[test]
    fn the_first_man_to_cut_a_pass_goes_when_it_is_struck() {
        use crate::context::{MatchConfig, MatchContext};
        use crate::plugins::key;
        use crate::state::{MatchState, Pending, Possession};

        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let me = m.away.players[4].id;
        let receiver = m.home.players[6].id;
        let passer = m.home.players[5].id;
        let tick = 10_000;
        let scene = |due: Option<u64>| {
            let mut hidden = GroundTruth::for_match(42, &m);
            let mut chain = EventChain::new();
            let mut ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: MatchConfig::default(),
            };
            let mut s = MatchState::new(&m);
            s.possession = Possession::Home;
            s.spatial.set_carrier(None);
            // Rolling along the ground towards the receiver.
            s.spatial.set_ball_in_flight((3000, 3400, 0), (150, 0, 0));
            let me_at = (4500, 3600);
            s.spatial.set_position(me, me_at);
            s.spatial.set_position(receiver, (7000, 3400));
            s.spatial.set_position(passer, (2900, 3400));
            s.pending = Some(Pending {
                // Struck the believed reaction ago (0,3 s): he has seen it.
                launched: tick - 3,
                shot: None,
                interceptor: None,
                passer: Some(passer),
                receiver: Some(receiver),
                closest_cm: None,
                through: false,
                cross: false,
                foot: None,
                restart: false,
                throw_in: false,
                indirect: false,
                action_id: None,
            });
            s.perception
                .memory
                .see(&[(key(me), me_at, 180), (key(receiver), (7000, 3400), 0)]);
            if let Some(t) = due {
                s.offball_due.insert(me, t);
            }
            s.decide_off_ball(tick, &mut ctx);
            s.spatial.act(me)
        };
        let due_now = scene(None);
        let due_later = scene(Some(tick + 100));
        assert_eq!(
            due_now,
            Some(OffBallAct::GoToBall),
            "free to read, he cuts it"
        );
        assert_eq!(
            due_later, due_now,
            "his clock still running, he still sees the ball struck"
        );
    }

    /// SIM 169: the same player, the same latency still running, the same
    /// abilities. He was going to a loose ball; an opponent takes it. If
    /// that opponent is within his reach he reads the new scene at once;
    /// beyond his reach he keeps going. The *how* — press, go in, hold —
    /// stays his own reading in `choose_off_ball`.
    #[test]
    fn a_runner_at_a_new_carrier_reads_him_only_within_reach() {
        let tick = 10_000;
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let me = m.away.players[5].id;
        let carrier = m.home.players[5].id;
        let reach = i64::from(GroundTruth::new(42, m.id).duel_balance().reach_cm);

        let scene = |gap: i64| {
            let mut hidden = GroundTruth::for_match(42, &m);
            let mut chain = EventChain::new();
            let mut ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: crate::context::MatchConfig::default(),
            };
            let mut s = MatchState::new(&m);
            let at = 5_000 + i32::try_from(gap).expect("reach fits");
            s.spatial.set_position(me, (5000, 3400));
            s.spatial.set_position(carrier, (at, 3400));
            s.spatial.set_ball_in_flight((at, 3400, 0), (0, 0, 0));
            s.spatial.set_carrier(Some(carrier));
            s.spatial.set_act(me, OffBallAct::GoToBall);
            s.offball_due.insert(me, tick + 100);
            s.remember(ctx.hidden);
            s.decide_off_ball(tick, &mut ctx);
            s.spatial.act(me)
        };

        assert_ne!(
            scene(reach - 20),
            Some(OffBallAct::GoToBall),
            "the carrier is in reach: he must read him now"
        );
        assert_eq!(
            scene(reach * 3),
            Some(OffBallAct::GoToBall),
            "the carrier is out of reach: his own clock still runs"
        );
    }

    /// SIM 184 (DD-41): a receiver standing on the ball with no destination
    /// reads it once instead of waiting out the clock of his last possession.
    /// A moving carrier keeps his pace, and a choice of `Hold` is not undone.
    #[test]
    fn a_new_carrier_decides_without_waiting_for_the_old_clock() {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let carrier = m.home.players[5].id;
        let mut hidden = GroundTruth::for_match(42, &m);
        let mut chain = EventChain::new();
        let mut ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            trace: None,
            config: crate::context::MatchConfig::default(),
        };
        let mut s = MatchState::new(&m);
        let at = (5000, 3400);
        s.spatial.set_position(carrier, at);
        s.spatial.set_ball_in_flight((at.0, at.1, 0), (0, 0, 0));
        s.spatial.set_carrier(Some(carrier));
        s.last_carrier = Some(m.away.players[5].id);
        s.latencies.insert(carrier, 1000);

        s.decide(10, &mut ctx);

        assert!(
            s.last_decision.is_some(),
            "the new carrier must have chosen"
        );
        let due = s.latencies.get(&carrier).copied().unwrap_or(0);
        assert!(
            due < 1000,
            "his next decision is due after his new read, not the old clock (due={due})"
        );
        if due > 11 {
            s.decide(11, &mut ctx);
            assert_eq!(
                s.latencies.get(&carrier).copied().unwrap_or(0),
                due,
                "one read per possession: a choice of Hold is not undone"
            );
        }
    }

    /// SIM 184 (DD-41): the duration of the chain is read from what the
    /// player perceives (ADR-044 §6, ADR-062). An opponent at his feet he
    /// has never seen is not a pressing threat. Before, `latency_scene`
    /// read his true position and slowed him down for a man he could not
    /// know was there.
    #[test]
    fn an_unseen_opponent_does_not_extend_the_chain() {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let me = m.home.players[5].id;
        let opp = m.away.players[5].id;
        let mut s = MatchState::new(&m);

        s.spatial.set_position(me, (5000, 3400));
        s.spatial.set_position(opp, (5010, 3400));
        // No perceive phase has run: `opp` has never been in his cone.

        assert_eq!(s.latency_scene(me, &[opp]), (0.0, 0.0));
    }

    /// SIM 184 (DD-41): the one who plays the ball is the carrier, a physical
    /// fact, not the man of his side nearest to the ball's coordinates. A
    /// tie on distance is broken by slot, so the carrier here is *not* the
    /// nearest; he must still decide. Before, `pick_from_space` chose the
    /// lower slot and the gate `carrier() == attacker` silenced him.
    #[test]
    fn the_carrier_decides_even_when_a_mate_is_nearest() {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let carrier = m.home.players[5].id;
        let mate = m.home.players[3].id;
        let mut hidden = GroundTruth::for_match(42, &m);
        let mut chain = EventChain::new();
        let mut ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            trace: None,
            config: crate::context::MatchConfig::default(),
        };
        let mut s = MatchState::new(&m);
        let at = (5000, 3400);

        s.spatial.set_position(carrier, at);
        s.spatial.set_position(mate, at);
        s.spatial.set_ball_in_flight((at.0, at.1, 0), (0, 0, 0));
        s.spatial.set_carrier(Some(carrier));
        s.latencies.insert(carrier, 0);

        s.decide(10_000, &mut ctx);

        assert!(
            s.spatial.carry_target().is_some(),
            "the carrier must have played the ball, whoever is nearest to it"
        );
    }
}
