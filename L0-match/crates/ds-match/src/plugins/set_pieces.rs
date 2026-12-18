//! The set pieces plugin.
//!
//! The set-pieces plugin (ADR-063 §4; Laws 13-17, Law 10 for the
//! shoot-out): who takes a restart, where everyone stands, the kicks from
//! the mark. Moved here from `state.rs` (2026-11-15) as methods of the
//! match state they act on.

use ds_core::ids::PlayerId;
use ds_match_api::{MatchPlugin, PluginCard};

use crate::context::MatchContext;
use crate::perception::distance_squared;
use crate::state::{MatchState, Possession, nearest_in_squad, pitch_cm};
use ds_core::dmath;

/// The set pieces.
#[derive(Debug, Clone, Copy, Default)]
pub struct SetPieces;

impl MatchPlugin for SetPieces {
    fn card(&self) -> PluginCard {
        crate::registry::card("set_pieces")
    }
}

impl MatchState {
    /// Applies a restart: the nearest player of the restarting side goes to
    /// the spot, the ball is placed at rest at his feet, and it is his.
    /// Returns the taker.
    pub(crate) fn apply_restart(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        restart: crate::rules::Restart,
    ) -> Option<PlayerId> {
        let taker = self.restart_taker(ctx, &restart)?;
        self.spatial.set_position(taker, restart.spot);
        self.stop_for_restart(ctx, tick, &restart);
        self.spatial.set_carrier(Some(taker));
        self.clear_the_spot(ctx, &restart, (taker, false));
        if restart.kind == crate::rules::RestartKind::Penalty {
            // He kicks before anyone can come back into the area (Law 14:
            // they stay out until the ball is kicked).
            self.latencies.remove(&taker);
        }
        Some(taker)
    }

    /// Play stops for a restart: the flight and the offside marks are over,
    /// the ball is placed at rest on the spot with nobody on it, and it
    /// belongs to the restarting side (one place for both kinds of restart;
    /// code audit D: the block was written in each).
    fn stop_for_restart(
        &mut self,
        ctx: &MatchContext<'_>,
        tick: u64,
        restart: &crate::rules::Restart,
    ) {
        self.stoppage = true;
        self.resolve_pending(ctx, tick, crate::trace::ResolutionOutcome::Interrupted);
        self.offside_at_pass.clear();
        self.restart_pass = Some(restart.kind);
        // Out of play nobody has it, even if it went out under his foot.
        self.spatial.set_carrier(None);
        self.spatial
            .set_ball_in_flight((restart.spot.0, restart.spot.1, 0), (0, 0, 0));
        self.spatial.advance_ball();
        self.claim_possession(match restart.side {
            crate::rules::Side::Home => Possession::Home,
            crate::rules::Side::Away => Possession::Away,
        });
    }

    /// Puts `id` at `place` for a restart, or, with `walk`, sends him there
    /// running (SIM 150, `BEHAVIOURS.md` 25-26).
    fn place_for_restart(&mut self, id: PlayerId, place: (i32, i32), walk: bool) {
        if walk {
            self.spatial.send(id, place, true);
        } else {
            self.spatial.set_position(id, place);
        }
    }

    /// A restart during play (SIM 150, `BEHAVIOURS.md` 25-27): the ball is
    /// placed, the taker runs to it, the opponents go out of the distance
    /// and the wall to its place, each at his own pace, and the restart is
    /// taken when they are there (`resume_restart`). After a goal everyone
    /// walks back to his half, and the kick-off waits the time a real one
    /// takes. Before, the taker was put on the ball and the others pushed
    /// away in one tick: 74 jumps of 10 to 27 m in a match.
    pub(crate) fn call_restart(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        restart: crate::rules::Restart,
        goal_party: Option<GoalParty>,
    ) -> Option<PlayerId> {
        let taker = self.restart_taker(ctx, &restart)?;
        self.stop_for_restart(ctx, tick, &restart);
        self.spatial.clear_sent();
        self.spatial.send(taker, restart.spot, true);
        self.clear_the_spot(ctx, &restart, (taker, true));
        let kick_off = restart.kind == crate::rules::RestartKind::KickOff;
        let tps = f64::from(ctx.config.ticks_per_second.max(1));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let most = (crate::balance::StoppageTime::load().goal_to_kick_off_s * tps).round() as u64;
        let party = if kick_off {
            // Back to his half, walking (Law 8): his place in his side's
            // block at the kick-off.
            let ids: Vec<(PlayerId, bool)> = ctx
                .match_
                .home
                .players
                .iter()
                .map(|p| (p.id, true))
                .chain(ctx.match_.away.players.iter().map(|p| (p.id, false)))
                .collect();
            let restarting_home = restart.side == crate::rules::Side::Home;
            let scoring_home = !restarting_home;
            let celebration = goal_party.filter(|p| p.side_home == scoring_home);
            let (home_gk, away_gk) = (
                self.spatial.goalkeeper(true),
                self.spatial.goalkeeper(false),
            );
            let keeper = |id: PlayerId| id == home_gk || id == away_gk;
            for (id, home) in ids {
                // The keepers stay at their goals: one running to the
                // other goal would have to come back before the kick-off.
                if id == taker || keeper(id) {
                    continue;
                }
                if let Some(p) = celebration.filter(|p| home == p.side_home) {
                    // The side that scored goes to the goal together:
                    // the party lasts half the pause a real kick-off
                    // takes, then they walk back into their block.
                    self.spatial.send(id, p.point, true);
                } else if let Some(place) =
                    self.spatial
                        .block_target(id, restart.spot, home == restarting_home, true)
                {
                    self.spatial.send(id, place, false);
                }
            }
            celebration.map(|p| Party {
                side_home: p.side_home,
                until: tick + most / 2,
            })
        } else {
            None
        };
        self.waiting = Some(Waiting {
            taker,
            kind: restart.kind,
            spot: restart.spot,
            ready_at: if kick_off { tick + most } else { tick },
            // The referee waits for the men sent no longer than that time
            // (not at the kick-off: Law 8 waits for everyone).
            until: tick + most,
            party,
        });
        Some(taker)
    }

    /// The restart called is taken once its taker is at the ball, the men
    /// sent are where they were sent, and (after a goal) the time a real
    /// kick-off takes has passed (SIM 150). The referee waits no longer
    /// than that time for anyone: a man pinned by another body never stops
    /// the match.
    pub(crate) fn resume_restart(&mut self, tick: u64) {
        let Some(mut w) = self.waiting else { return };
        // The taker went off (the fouled man, replaced at this stoppage):
        // the nearest of his side takes it, and runs to the ball.
        if self.spatial.agent(w.taker).is_none() {
            let side = crate::perception::team_of(w.taker);
            // On the pitch only (SIM 196): `iter()` also holds the men sent
            // or carried off by the bench, who can never reach the ball, and
            // the restart then waited for ever.
            let Some(next) = self
                .spatial
                .on_pitch()
                .filter(|(id, _)| crate::perception::team_of(**id) == side)
                .min_by_key(|(id, a)| (distance_squared(a.position, w.spot), id.slot()))
                .map(|(id, _)| *id)
            else {
                return;
            };
            w.taker = next;
            self.waiting = Some(w);
            self.spatial.send(next, w.spot, true);
        }
        if let Some(p) = w.party {
            if tick >= p.until {
                // The party is over: the side that scored walks back into
                // its block for the kick-off (Law 8).
                let ids: Vec<PlayerId> = self
                    .spatial
                    .iter()
                    .filter(|(id, _)| (crate::perception::team_of(**id) == 0) == p.side_home)
                    .map(|(id, _)| *id)
                    .collect();
                for id in ids {
                    if let Some(place) = self.spatial.block_target(id, w.spot, false, true) {
                        self.spatial.send(id, place, false);
                    }
                }
                w.party = None;
                self.waiting = Some(w);
            }
        }
        if w.kind == crate::rules::RestartKind::KickOff {
            // Whoever came on since (a substitute takes his man's place,
            // maybe in the other half) is sent to his place too.
            self.spatial.send_back_to_own_half(w.taker, w.spot);
        }
        let reach = i64::from(2 * crate::spatial::BODY_RADIUS_CM);
        let at_ball = self
            .spatial
            .agent(w.taker)
            .is_some_and(|a| distance_squared(a.position, w.spot) <= reach * reach);
        // The kick-off only with everyone but the kicker in his own half
        // (Law 8): a real referee never starts it otherwise. The other
        // restarts wait for the men sent no longer than the measured time.
        let ready = if w.kind == crate::rules::RestartKind::KickOff {
            tick >= w.ready_at && at_ball && self.spatial.all_in_own_half(w.taker)
        } else {
            tick >= w.ready_at && at_ball && (self.spatial.all_arrived() || tick >= w.until)
        };
        if !ready {
            return;
        }
        self.waiting = None;
        self.spatial.clear_sent();
        self.spatial.set_carrier(Some(w.taker));
        if w.kind == crate::rules::RestartKind::Penalty {
            // He kicks before anyone can come back into the area (Law 14).
            self.latencies.remove(&w.taker);
        }
    }

    /// Who takes a restart (plan L0-CLOSE step 7, ADR-080): a goal kick
    /// belongs to the keeper; a throw-in to the wide man or full back on
    /// that side; a corner or a free kick to the best deliverer among the
    /// outfield players within `offball.json` `taker_radius_cm`; a penalty to the best
    /// finisher. A kick-off is taken by the nearest man. These are the
    /// players' own tendencies by role and by the technique a team knows
    /// from training, not an order from the engine: the chosen man still
    /// walks to the ball (`BEHAVIOURS.md` 25).
    pub(crate) fn restart_taker(
        &self,
        ctx: &mut MatchContext<'_>,
        restart: &crate::rules::Restart,
    ) -> Option<PlayerId> {
        use crate::rules::RestartKind;
        let radius = i64::from(ctx.hidden.offball_balance().taker_radius_cm);
        let squad = match restart.side {
            crate::rules::Side::Home => &ctx.match_.home,
            crate::rules::Side::Away => &ctx.match_.away,
        };
        if restart.kind == RestartKind::Penalty {
            if let Some(t) = self.shootout_taker {
                return Some(t);
            }
        }
        // The man his coach named (ADR-128 §3), if he is on the pitch: the
        // penalty, the corner, and the free kick in shooting range (the
        // range that forms the wall); otherwise the reading below.
        if let Some(t) = &squad.takers {
            let on = |id: &PlayerId| self.spatial.agent(*id).is_some();
            let (length, width) = pitch_cm(ctx);
            let goal_x = if restart.side == crate::rules::Side::Home {
                length
            } else {
                0
            };
            let d = dmath::hypot(
                f64::from(restart.spot.0 - goal_x),
                f64::from(restart.spot.1 - width / 2),
            );
            #[allow(clippy::cast_precision_loss)]
            let in_range = d <= ds_orchestrator::ShotChoiceBalance::load().shot_range_cm as f64;
            let named = match restart.kind {
                RestartKind::Penalty => t.penalty.iter().copied().find(|id| on(id)),
                RestartKind::Corner => t.corner.filter(|id| on(id)),
                RestartKind::FreeKick | RestartKind::IndirectFreeKick if in_range => {
                    t.free_kick.filter(|id| on(id))
                }
                _ => None,
            };
            if named.is_some() {
                return named;
            }
        }
        let nearest = nearest_in_squad(&self.spatial, squad, restart.spot);
        // The goal kick belongs to the man with the gloves, not to the
        // formation's first slot after a send-off in play (SIM 238, #5).
        let keeper = Some(
            self.spatial
                .goalkeeper(restart.side == crate::rules::Side::Home),
        )
        .filter(|id| self.spatial.agent(*id).is_some());
        let within = |id: PlayerId| {
            self.spatial
                .agent(id)
                .is_some_and(|a| distance_squared(a.position, restart.spot) <= radius * radius)
        };
        match restart.kind {
            RestartKind::GoalKick => keeper.or(nearest),
            RestartKind::KickOff => nearest,
            RestartKind::ThrowIn => {
                let (_, width) = pitch_cm(ctx);
                let low = restart.spot.1 <= width / 2;
                let wide_on_side = squad
                    .players
                    .iter()
                    .skip(1)
                    .filter(|p| matches!(p.role.as_str(), "wide_midfielder" | "full_back"))
                    .filter_map(|p| self.spatial.agent(p.id).map(|a| (p.id, a.position)))
                    .filter(|(_, at)| (at.1 <= width / 2) == low)
                    .min_by_key(|(id, at)| (distance_squared(*at, restart.spot), id.slot()));
                wide_on_side.map_or(nearest, |(id, _)| Some(id))
            }
            RestartKind::Corner
            | RestartKind::FreeKick
            | RestartKind::IndirectFreeKick
            | RestartKind::Penalty => {
                let mut near: Vec<(i64, PlayerId)> = squad
                    .players
                    .iter()
                    .skip(1)
                    .filter(|p| within(p.id))
                    .filter_map(|p| {
                        self.spatial
                            .agent(p.id)
                            .map(|a| (distance_squared(a.position, restart.spot), p.id))
                    })
                    .collect();
                near.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.slot().cmp(&y.1.slot())));
                let ids: Vec<PlayerId> = near.into_iter().map(|(_, id)| id).collect();
                ctx.hidden
                    .set_piece_taker(&ids, restart.kind == RestartKind::Penalty)
                    .or(nearest)
            }
        }
    }

    /// The distances of the Laws (Laws 13-14), applied to the players: at
    /// a free kick or a corner the opponents stand at least 9.15 m from the
    /// ball; at a penalty everyone but the taker and the defending keeper
    /// leaves the penalty area, and the keeper stands on his line between
    /// the posts.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn clear_the_spot(
        &mut self,
        ctx: &mut MatchContext<'_>,
        restart: &crate::rules::Restart,
        (taker, walk): (PlayerId, bool),
    ) {
        use crate::rules::RestartKind;
        // Laws 8 and 13: the centre circle's radius (code audit C5: 915).
        let distance_cm = i64::from(self.laws.law1.centre_circle_radius_cm);
        let (length, width) = pitch_cm(ctx);
        let restarting_home = restart.side == crate::rules::Side::Home;
        let ids: Vec<(PlayerId, bool)> = ctx
            .match_
            .home
            .players
            .iter()
            .map(|p| (p.id, true))
            .chain(ctx.match_.away.players.iter().map(|p| (p.id, false)))
            .collect();
        match restart.kind {
            RestartKind::FreeKick | RestartKind::IndirectFreeKick | RestartKind::Corner => {
                for (id, home) in ids {
                    if home == restarting_home {
                        continue;
                    }
                    let Some(p) = self.spatial.agent(id).map(|a| a.position) else {
                        continue;
                    };
                    let d2 = distance_squared(p, restart.spot);
                    if d2 >= distance_cm * distance_cm {
                        continue;
                    }
                    // Back along the line from the ball, or towards his
                    // goal if he stands on it.
                    let (dx, dy) = (
                        i64::from(p.0 - restart.spot.0),
                        i64::from(p.1 - restart.spot.1),
                    );
                    let len = d2.isqrt();
                    let (ux, uy) = if len == 0 {
                        (if home { -1 } else { 1 }, 0)
                    } else {
                        (dx, dy)
                    };
                    let l = if len == 0 { 1 } else { len };
                    let to = (
                        i32::try_from(i64::from(restart.spot.0) + ux * distance_cm / l)
                            .unwrap_or(restart.spot.0)
                            .clamp(0, length),
                        i32::try_from(i64::from(restart.spot.1) + uy * distance_cm / l)
                            .unwrap_or(restart.spot.1)
                            .clamp(0, width),
                    );
                    self.place_for_restart(id, to, walk);
                }
                if matches!(
                    restart.kind,
                    RestartKind::FreeKick | RestartKind::IndirectFreeKick
                ) {
                    self.form_wall(ctx, restart, (restarting_home, walk));
                }
            }
            RestartKind::Penalty => {
                // The goal the penalty is kicked at.
                let goal_x = if restarting_home { length } else { 0 };
                // Outside the area and 9.15 m behind the mark.
                let back = self
                    .laws
                    .law1
                    .penalty_area_depth_cm
                    .max(self.laws.penalty_spot_cm + self.laws.law1.centre_circle_radius_cm)
                    + 100;
                let edge = if restarting_home { length - back } else { back };
                let defending_keeper = Some(self.spatial.goalkeeper(!restarting_home));
                for (id, _) in ids {
                    if id == taker {
                        continue;
                    }
                    if Some(id) == defending_keeper {
                        self.place_for_restart(id, (goal_x, width / 2), walk);
                        continue;
                    }
                    let Some(p) = self.spatial.agent(id).map(|a| a.position) else {
                        continue;
                    };
                    let inside = (p.0 - goal_x).abs() < (edge - goal_x).abs();
                    if inside {
                        self.place_for_restart(id, (edge, p.1), walk);
                    }
                }
            }
            RestartKind::GoalKick => {
                // Law 16: the opponents stay outside the penalty area until
                // the ball is in play (SIM 203, T18: before, they stood by
                // the keeper and took his first pass in the area).
                let own_goal_x = if restarting_home { 0 } else { length };
                let depth = self.laws.law1.penalty_area_depth_cm;
                let half_w = self.laws.law1.penalty_area_half_width_cm;
                let edge = if restarting_home {
                    depth + 100
                } else {
                    length - depth - 100
                };
                for (id, home) in ids {
                    if home == restarting_home {
                        continue;
                    }
                    let Some(p) = self.spatial.agent(id).map(|a| a.position) else {
                        continue;
                    };
                    let inside =
                        (p.0 - own_goal_x).abs() <= depth && (p.1 - width / 2).abs() <= half_w;
                    if inside {
                        self.place_for_restart(id, (edge, p.1), walk);
                    }
                }
            }
            RestartKind::KickOff | RestartKind::ThrowIn => {}
        }
    }

    /// The order in which `side` takes its kicks in the shoot-out (Law 10):
    /// the players on the pitch at the end, best taker first, by the same
    /// measure the team uses for a penalty in the match; `count` of them
    /// (the larger team leaves out its last, to equal the other).
    pub(crate) fn shootout_order(
        &self,
        ctx: &mut MatchContext<'_>,
        home: bool,
        count: usize,
    ) -> Vec<PlayerId> {
        let squad = if home {
            &ctx.match_.home
        } else {
            &ctx.match_.away
        };
        let mut left: Vec<PlayerId> = squad
            .players
            .iter()
            .map(|p| p.id)
            .filter(|id| self.spatial.agent(*id).is_some())
            .collect();
        let mut order = Vec::new();
        // The order his coach named comes first (ADR-128 §3).
        if let Some(t) = &squad.takers {
            for id in &t.penalty {
                if order.len() < count && left.contains(id) {
                    left.retain(|x| x != id);
                    order.push(*id);
                }
            }
        }
        while order.len() < count {
            let Some(best) = ctx.hidden.set_piece_taker(&left, true) else {
                break;
            };
            left.retain(|id| *id != best);
            order.push(best);
        }
        order
    }

    /// How many players `home`'s side has on the pitch.
    pub(crate) fn on_pitch_count(&self, ctx: &MatchContext<'_>, home: bool) -> usize {
        let squad = if home {
            &ctx.match_.home
        } else {
            &ctx.match_.away
        };
        squad
            .players
            .iter()
            .filter(|p| self.spatial.agent(p.id).is_some())
            .count()
    }

    /// Sends `taker` to the mark for one kick of the shoot-out (Law 10).
    pub(crate) fn place_shootout_kick(
        &mut self,
        ctx: &mut MatchContext<'_>,
        tick: u64,
        home: bool,
        taker: PlayerId,
    ) {
        let (length, width) = pitch_cm(ctx);
        let (side, goal) = if home {
            (crate::rules::Side::Home, (length, width / 2))
        } else {
            (crate::rules::Side::Away, (0, width / 2))
        };
        let restart = crate::rules::foul_restart(side, goal, true, goal, self.laws.penalty_spot_cm);
        self.shootout_taker = Some(taker);
        self.waiting = None;
        self.spatial.clear_sent();
        let _ = self.apply_restart(ctx, tick, restart);
        self.shootout_taker = None;
    }

    /// Whether the kick of `taker` is completed (Law 10): the ball has left
    /// his foot and stopped, gone out, or been played by someone else.
    pub(crate) fn shootout_kick_done(&self, taker: PlayerId, struck: bool) -> bool {
        struck
            && (self.spatial.carrier().is_some_and(|c| c != taker)
                || self.spatial.ball_state() == crate::spatial::BallState::Loose
                || self
                    .restart_pass
                    .is_some_and(|k| k != crate::rules::RestartKind::Penalty))
    }

    /// The wall (Law 13, OI-105, OI-109): at a free kick the shooter can
    /// score from, the defenders cover the part of the goal their keeper
    /// cannot reach, shoulder to shoulder, 9.15 m from the ball on the
    /// line to the near post. How many: that part of the goal, seen from
    /// the ball, measured at the wall, over the width of a body. Who: the
    /// outfield defenders nearest to the places. They hold there until the
    /// kick. No number of its own: the keeper's reach and dive
    /// (`save.json`), the goal (`obstacles.json`), the distance of the Law,
    /// the body (`BODY_RADIUS_CM`), the shooter's range (`shot_choice.json`).
    pub(crate) fn form_wall(
        &mut self,
        ctx: &mut MatchContext<'_>,
        restart: &crate::rules::Restart,
        (restarting_home, walk): (bool, bool),
    ) {
        // Law 13: the wall stands at the centre circle's radius (code audit
        // C5: 915).
        let distance_cm = f64::from(self.laws.law1.centre_circle_radius_cm);
        let (length, width) = pitch_cm(ctx);
        let goal = (if restarting_home { length } else { 0 }, width / 2);
        let dist = dmath::hypot(
            f64::from(restart.spot.0 - goal.0),
            f64::from(restart.spot.1 - goal.1),
        );
        let range = ds_orchestrator::ShotChoiceBalance::load().shot_range_cm;
        #[allow(clippy::cast_precision_loss)]
        if dist > range as f64 || dist <= distance_cm {
            return;
        }
        let defenders = if restarting_home {
            &ctx.match_.away
        } else {
            &ctx.match_.home
        };
        let keeper = Some(self.spatial.goalkeeper(!restarting_home));
        let cover = keeper.map_or(0.0, |k| {
            let height = self.bodies.get(&k).map_or(0.0, |b| b.height_cm);
            // The keeper's own reach and dive, read by the actor (ADR-112).
            ctx.hidden.wall_cover_cm(k, height)
        });
        let half = f64::from(self.obstacle_balance.goal_half_width_cm);
        // The keeper at the middle covers `cover` on each side: what is left
        // of the goal, measured at the wall.
        let gap = 2.0f64.mul_add(half, -2.0 * cover).max(0.0) * distance_cm / dist;
        let body = f64::from(2 * crate::spatial::BODY_RADIUS_CM);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let men = (gap / body).ceil() as usize;
        if men == 0 {
            return;
        }
        // The near post, and the line from the ball to it, cut at 9.15 m.
        let near: f64 = if restart.spot.1 <= goal.1 { -1.0 } else { 1.0 };
        let post = (f64::from(goal.0), near.mul_add(half, f64::from(goal.1)));
        let (bx, by) = (f64::from(restart.spot.0), f64::from(restart.spot.1));
        let to_post = (post.0 - bx, post.1 - by);
        let len = dmath::hypot(to_post.0, to_post.1).max(1.0);
        let (ux, uy) = (to_post.0 / len, to_post.1 / len);
        let first = (ux.mul_add(distance_cm, bx), uy.mul_add(distance_cm, by));
        // Inward, across the line of the shot, towards the middle of goal.
        let (mut px, mut py) = (-uy, ux);
        if (f64::from(goal.1) - first.1) * py < 0.0 {
            (px, py) = (-px, -py);
        }
        #[allow(clippy::cast_precision_loss)]
        let places: Vec<(i32, i32)> = (0..men)
            .map(|k| {
                let off = body * (k as f64 + 0.5);
                #[allow(clippy::cast_possible_truncation)]
                (
                    (px.mul_add(off, first.0).round() as i32).clamp(0, length),
                    (py.mul_add(off, first.1).round() as i32).clamp(0, width),
                )
            })
            .collect();
        let mut free: Vec<PlayerId> = defenders
            .players
            .iter()
            .map(|p| p.id)
            .filter(|id| Some(*id) != keeper && self.spatial.agent(*id).is_some())
            .collect();
        for place in places {
            let Some((i, id)) = free
                .iter()
                .enumerate()
                .filter_map(|(i, id)| {
                    self.spatial
                        .agent(*id)
                        .map(|a| (distance_squared(a.position, place), i, *id))
                })
                .min()
                .map(|(_, i, id)| (i, id))
            else {
                break;
            };
            free.remove(i);
            self.place_for_restart(id, place, walk);
            self.spatial.set_act(id, ds_orchestrator::OffBallAct::Cover);
            self.spatial.set_act_target(id, place);
            self.offball_due.insert(id, u64::MAX);
            self.wall.push(id);
        }
    }

    /// The wall breaks up once the free kick is taken: its men choose again.
    pub(crate) fn release_wall(&mut self) {
        if self.restart_pass.is_none() {
            for id in std::mem::take(&mut self.wall) {
                self.offball_due.remove(&id);
            }
        }
    }
}

/// The side that scored and the point it runs to before the kick-off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GoalParty {
    /// Whether the side that scored is the home side.
    pub(crate) side_home: bool,
    /// Where the goal was scored, in cm.
    pub(crate) point: (i32, i32),
}

/// A goal party in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Party {
    /// Whether the side celebrating is the home side.
    pub(crate) side_home: bool,
    /// The tick after which it walks back into its block.
    pub(crate) until: u64,
}

/// A restart called and not yet taken (SIM 150).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Waiting {
    /// Who takes it.
    pub(crate) taker: PlayerId,
    /// What it is.
    pub(crate) kind: crate::rules::RestartKind,
    /// Where the ball is.
    pub(crate) spot: (i32, i32),
    /// The tick before which it is not taken (after a goal).
    pub(crate) ready_at: u64,
    /// The tick after which the referee waits for nobody but the taker.
    pub(crate) until: u64,
    /// The goal party still in progress, if any (SIM 183).
    pub(crate) party: Option<Party>,
}

#[cfg(test)]
mod tests {
    use super::GoalParty;
    use crate::context::MatchContext;
    use crate::rules::{RestartKind, Side};
    use crate::state::{MatchState, nearest_in_squad, pitch_cm};
    use ds_match_api::MatchPlugin;
    use ds_orchestrator::GroundTruth;
    use ds_stats::EventChain;

    /// Who would take `restart`, from the positions at the start of the
    /// match (the tests below choose spots on the touchlines and in the
    /// corners, where those positions are the ones that matter).
    fn taker(kind: RestartKind, spot: (i32, i32), side: Side) -> Option<ds_core::ids::PlayerId> {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let mut hidden = GroundTruth::for_match(42, &m);
        let mut chain = EventChain::new();
        let mut ctx = MatchContext {
            match_: &m,
            hidden: &mut hidden,
            chain: &mut chain,
            trace: None,
            config: crate::context::MatchConfig::default(),
        };
        let s = MatchState::new(&m);
        s.restart_taker(&mut ctx, &crate::rules::Restart { side, spot, kind })
    }

    /// The wall of a free kick at `spot` for the home side: its men and
    /// where they stand.
    fn wall_at(spot: (i32, i32)) -> Vec<(i32, i32)> {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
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
        let _ = s.apply_restart(
            &mut ctx,
            0,
            crate::rules::free_kick(crate::rules::Side::Home, spot),
        );
        s.wall
            .iter()
            .filter_map(|id| s.spatial.agent(*id).map(|a| a.position))
            .collect()
    }

    /// P1 (Law 13, OI-109): a free kick within the shooter's range has its
    /// wall, about 9.15 m from the ball; the twin, a free kick from the
    /// middle of the pitch, has none.
    #[test]
    fn a_free_kick_in_range_has_its_wall() {
        let near = wall_at((8700, 3000));
        assert!(!near.is_empty(), "a wall at 18 m");
        for p in &near {
            let d = crate::perception::distance_squared(*p, (8700, 3000)).isqrt();
            assert!((860..=980).contains(&d), "{d} cm from the ball");
        }
        assert!(wall_at((5250, 3400)).is_empty(), "no wall from the middle");
    }

    /// ADR-080: the taker follows his role and the quality of his foot, not
    /// simply who happens to stand nearest. The keeper takes his goal kick,
    /// the man of the wide side takes the throw-in, and the best deliverer
    /// among the near men takes the corner or the free kick. The home
    /// side's left, its full back's touchline, is the high y (SIM 251).
    #[test]
    fn restarts_go_to_the_man_whose_role_and_foot_fit() {
        assert_eq!(
            taker(RestartKind::GoalKick, (100, 3400), Side::Home).map(ds_core::ids::EntityId::slot),
            Some(0),
            "the keeper's goal kick"
        );
        assert!(
            matches!(
                taker(RestartKind::ThrowIn, (3000, 6800), Side::Home)
                    .map(ds_core::ids::EntityId::slot),
                Some(1 | 5)
            ),
            "the wide man or full back on the near side"
        );
        assert!(
            matches!(
                taker(RestartKind::ThrowIn, (3000, 0), Side::Home)
                    .map(ds_core::ids::EntityId::slot),
                Some(4 | 8)
            ),
            "the wide man or full back on the far side"
        );

        for kind in [RestartKind::Corner, RestartKind::FreeKick] {
            let spot = (6_000, 1_200);
            let got = taker(kind, spot, Side::Home).expect("taker");
            let m = ds_fixtures::match_fixture(42).expect("fixture");
            let mut hidden = GroundTruth::for_match(42, &m);
            let s = MatchState::new(&m);
            let ids: Vec<ds_core::ids::PlayerId> = m
                .home
                .players
                .iter()
                .skip(1)
                .filter_map(|p| {
                    s.spatial
                        .agent(p.id)
                        .map(|a| (p.id, crate::perception::distance_squared(a.position, spot)))
                })
                .filter(|(_, d)| *d <= 3000 * 3000)
                .map(|(id, _)| id)
                .collect();
            let mut quality = |id: ds_core::ids::PlayerId| {
                // The calculator's formula, not a copy (code audit B3).
                #[allow(clippy::cast_possible_truncation)]
                let mut c = |name| hidden.characteristic(id, name).unwrap_or(0.0) as f32;
                let (passing, left, right) = (c("passing"), c("left_foot"), c("right_foot"));
                ds_calculator::kick::set_piece_quality(passing, (left, right))
            };
            let best = ids
                .iter()
                .copied()
                .max_by(|a, b| quality(*a).total_cmp(&quality(*b)))
                .expect("candidates");
            let nearest = nearest_in_squad(&s.spatial, &m.home, spot).expect("nearest");
            assert_eq!(got, best, "{kind:?}");
            assert_ne!(best, nearest, "{kind:?}: the best foot is not the nearest");
        }
    }

    /// Twin (ADR-128 §3): the same corner and the same free kicks, with and
    /// without the takers the coach named. Named, his man goes to the
    /// corner however far he stands; at a free kick in shooting range too;
    /// at one far from goal the engine's reading stays.
    #[test]
    fn the_named_taker_goes_to_the_ball() {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        let named = m.home.players[2].id;
        let with = |kind: RestartKind, spot: (i32, i32), takers: bool| {
            let mut m = m.clone();
            if takers {
                m.home.takers = Some(ds_model::Takers {
                    penalty: vec![named],
                    corner: Some(named),
                    free_kick: Some(named),
                });
            }
            let mut hidden = GroundTruth::for_match(42, &m);
            let mut chain = EventChain::new();
            let mut ctx = MatchContext {
                match_: &m,
                hidden: &mut hidden,
                chain: &mut chain,
                trace: None,
                config: crate::context::MatchConfig::default(),
            };
            let s = MatchState::new(&m);
            s.restart_taker(
                &mut ctx,
                &crate::rules::Restart {
                    side: Side::Home,
                    spot,
                    kind,
                },
            )
        };
        let corner = (10_500, 0);
        assert_eq!(with(RestartKind::Corner, corner, true), Some(named));
        assert_ne!(with(RestartKind::Corner, corner, false), Some(named));
        assert_eq!(
            with(RestartKind::FreeKick, (8_500, 3_400), true),
            Some(named)
        );
        let far = (3_000, 3_400);
        assert_eq!(
            with(RestartKind::FreeKick, far, true),
            with(RestartKind::FreeKick, far, false)
        );
    }

    /// SIM 183 (DD-40, ADR-098): after a goal the side that scored runs to
    /// the goal together; half the pause later it walks back into its block
    /// for the kick-off. The conceding side goes straight to its places.
    #[test]
    fn the_side_that_scores_goes_to_the_goal_before_the_kick_off() {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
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
        let point = (10_500, 3_400);
        // Home kicks off: away has just scored.
        let restart = crate::rules::kick_off(Side::Home, pitch_cm(&ctx));
        let taker = s
            .call_restart(
                &mut ctx,
                100,
                restart,
                Some(GoalParty {
                    side_home: false,
                    point,
                }),
            )
            .expect("taker");
        let party = s.waiting.expect("waiting").party.expect("party");
        assert!(!party.side_home);
        for p in m.away.players.iter().skip(1) {
            assert_eq!(
                s.spatial.sent_to(p.id),
                Some(point),
                "{} runs to the goal",
                p.id.slot()
            );
        }
        for p in m.home.players.iter().skip(1) {
            if p.id == taker {
                continue;
            }
            assert_ne!(
                s.spatial.sent_to(p.id),
                Some(point),
                "{} goes to his place",
                p.id.slot()
            );
        }
        s.resume_restart(party.until - 1);
        assert!(
            s.waiting.expect("still waiting").party.is_some(),
            "the party is still on before its end"
        );
        s.resume_restart(party.until);
        let after = s.waiting.expect("still waiting");
        assert!(after.party.is_none(), "the party is over");
        for p in m.away.players.iter().skip(1) {
            assert_ne!(
                s.spatial.sent_to(p.id),
                Some(point),
                "{} walks back into his block",
                p.id.slot()
            );
        }
    }

    #[test]
    fn the_plugin_has_its_card() {
        assert!(super::SetPieces.card().is_valid());
        assert_eq!(super::SetPieces.card().name, "set_pieces");
    }
}
