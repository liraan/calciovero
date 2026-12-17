//! `simulate_match` — the shared simulation.
//!
//! This module contains the **only** implementation of the tick loop and
//! micro-decisions. Both `TextMatchEngine` (in `ds-match`) and a future
//! `ThreeDEngine` (in a separate crate, e.g. `ds-match-3d`) call
//! `simulate_match` and differ only in rendering.
//!
//! # Match structure (ADR-026)
//!
//! The match is two halves with separate clocks. The absolute tick is
//! continuous; the timestamp of an event is relative to its half. Each half
//! runs regulation, then a fixed point on the stoppage time: the recovery
//! is extended until the new events add no contribution. A contribution
//! rate above 1 is a divergent engine, caught by a guard.

use crate::balance::{StoppageTime, stoppage_for};
use crate::context::MatchContext;
use crate::record::TickRecord;
use crate::result::MatchResult;
use crate::state::MatchState;
use crate::trace::{TraceDigest, hash_public_state};
use ds_stats::{EventType, Half};
use std::collections::BTreeMap;

/// The guard: a recovery above the regulation length means the engine is
/// divergent (contribution rate >= 1). Panic in debug, clamp in release.
const GUARD_MINUTES: u64 = 45;

/// Runs the simulation and returns the `MatchResult`.
///
/// The returned `MatchResult` contains only data: score, events, statistics,
/// state hash. Rendering and narrative (text or 3D) are the
/// responsibility of the caller.
#[must_use]
pub fn simulate_match(ctx: &mut MatchContext<'_>) -> MatchResult {
    run(ctx, &mut Recorder::off())
}

/// Runs the simulation and also returns the tick record (IDEA-INFRA-018):
/// one [`TickRecord`] per tick, what the pitch looks like at that tick.
///
/// Recording observes and does not act: the `MatchResult` (and its state
/// hash) is identical to [`simulate_match`]'s for the same context.
#[must_use]
pub fn simulate_match_recorded(ctx: &mut MatchContext<'_>) -> (MatchResult, Vec<TickRecord>) {
    let mut records = Vec::new();
    let result = run(ctx, &mut Recorder::on(&mut records));
    (result, records)
}

/// Collects the tick records, or does nothing.
struct Recorder<'a> {
    out: Option<&'a mut Vec<TickRecord>>,
    /// The chain length after the previous recorded tick: the next
    /// record's events start here.
    seen: usize,
}

impl<'a> Recorder<'a> {
    const fn off() -> Self {
        Self { out: None, seen: 0 }
    }

    const fn on(out: &'a mut Vec<TickRecord>) -> Self {
        Self {
            out: Some(out),
            seen: 0,
        }
    }

    fn capture(&mut self, state: &MatchState, ctx: &MatchContext<'_>, tick: u64) {
        if let Some(out) = self.out.as_mut() {
            let len = ctx.chain.len();
            out.push(state.record(tick, ctx.config.ticks_per_second, self.seen..len));
            self.seen = len;
        }
    }

    /// The events emitted after the last tick (the full-time whistle) are
    /// attached to the last record, so the ranges cover the whole chain.
    fn close(&mut self, ctx: &MatchContext<'_>) {
        if let Some(last) = self.out.as_mut().and_then(|o| o.last_mut()) {
            last.events.end = ctx.chain.len();
        }
    }
}

/// One tick of the match: the substitutions due, the substrate, the
/// decision, and the record. The tick is played on `live`, the squads as
/// they are now (plan L0-CLOSE 10f: a substitution changes them).
fn step(
    state: &mut MatchState,
    ctx: &mut MatchContext<'_>,
    live: &mut ds_model::Match,
    t: u64,
    rec: &mut Recorder<'_>,
) {
    state.water_break_due(ctx, t);
    state.substitute_due(live, ctx.hidden, t, ctx.config.ticks_per_second);
    let mut now = MatchContext {
        match_: live,
        hidden: &mut *ctx.hidden,
        chain: &mut *ctx.chain,
        config: ctx.config,
        trace: ctx.trace.clone(),
    };
    state.tick(t, &mut now);
    state.decide(t, &mut now);
    rec.capture(state, &now, t);
}

/// The context with the squads as they are now (SIM 196): the kick-off and
/// the shoot-out read who is on the pitch after the substitutions, not the
/// starting squads. Before, a man who came on could not kick a penalty of
/// the shoot-out and the count of the kickers fell with every change.
fn on_live<'a>(ctx: &'a mut MatchContext<'_>, live: &'a ds_model::Match) -> MatchContext<'a> {
    MatchContext {
        match_: live,
        hidden: &mut *ctx.hidden,
        chain: &mut *ctx.chain,
        config: ctx.config,
        trace: ctx.trace.clone(),
    }
}

#[allow(clippy::too_many_lines)]
fn run(ctx: &mut MatchContext<'_>, rec: &mut Recorder<'_>) -> MatchResult {
    let tps = u64::from(ctx.config.ticks_per_second).max(1);
    let table = StoppageTime::load();

    let mut state = MatchState::new(ctx.match_);
    let mut live = ctx.match_.clone();

    // --- First half ---
    state.begin_half(Half::First, 0);
    state.kick_off(ctx, 0, Half::First);
    state.emit_boundary(ctx, 0, EventType::KickOff);
    let tick_after_first = run_half(
        &mut state,
        (ctx, &mut live),
        0,
        Half::First,
        tps,
        &table,
        rec,
    );

    // --- Half-time ---
    state.emit_boundary(ctx, tick_after_first, EventType::HalfTime);

    // --- Second half ---
    state.begin_half(Half::Second, tick_after_first);
    state.kick_off(&mut on_live(ctx, &live), tick_after_first, Half::Second);
    state.emit_boundary(ctx, tick_after_first, EventType::SecondHalf);
    let tick_after_second = run_half(
        &mut state,
        (ctx, &mut live),
        tick_after_first,
        Half::Second,
        tps,
        &table,
        rec,
    );

    // --- Extra time (Laws 7 and 10): the periods the referee's rule gives,
    // each with its stoppage; the coin before them (`Match.tosses`). The
    // same boundaries as the halves, told with the period they belong to.
    let extra = crate::rules::extra_time(&ctx.match_.rules, state.score_is_level());
    if !extra.is_empty() {
        // T14-bis: the ninety-minute boundary is still told when the
        // competition goes on; `ds-reference` reads the added time of the
        // second half from this whistle, not from the last event of extra
        // time. The match continues, so this is not the final `FullTime`.
        state.emit_boundary(ctx, tick_after_second, EventType::FullTime);
    }
    let mut end = tick_after_second;
    for (i, half) in extra.iter().copied().enumerate() {
        state.begin_half(half, end);
        state.kick_off(&mut on_live(ctx, &live), end, half);
        let start = if i == 0 {
            EventType::KickOff
        } else {
            EventType::SecondHalf
        };
        state.emit_boundary(ctx, end, start);
        end = run_half(&mut state, (ctx, &mut live), end, half, tps, &table, rec);
        if i + 1 < extra.len() {
            state.emit_boundary(ctx, end, EventType::HalfTime);
        }
    }

    // --- Full-time ---
    state.emit_boundary(ctx, end, EventType::FullTime);
    state.resolve_pending(ctx, end, crate::trace::ResolutionOutcome::Interrupted);

    // --- Penalties (Law 10): after the match has ended, when the
    // competition asks for a winner and the score is still level.
    if crate::rules::shootout(&ctx.match_.rules, state.score_is_level()) {
        state.begin_half(Half::Shootout, end);
        let result = shootout(&mut state, (ctx, &mut live), end, rec);
        state.set_shootout(Some(result));
        state.resolve_pending(ctx, end, crate::trace::ResolutionOutcome::Interrupted);
    }
    debug_assert!(
        state.pending.is_none(),
        "no pending action may survive the final whistle"
    );
    rec.close(ctx);

    let chain = std::mem::take(ctx.chain);

    // Compute trace digest before moving chain
    let trace_digest = if ctx.trace.is_some() {
        // Compute public state hash from final positions
        let mut positions = BTreeMap::new();
        // Get final positions from the live match
        for team in [&live.home, &live.away] {
            for p in &team.players {
                if let Some(agent) = state.spatial.agent(p.id) {
                    positions.insert(p.id, agent.position);
                }
            }
        }
        let ball = state.spatial.ball_3d();
        let public_state_hash = hash_public_state(&positions, ball, chain.events());

        // Compute event digest
        let mut hasher = blake3::Hasher::new();
        for e in chain.events() {
            let s = serde_json::to_string(e).unwrap();
            hasher.update(s.as_bytes());
        }
        let event_digest = hex::encode(hasher.finalize().as_bytes());

        // Collect 24 metrics
        let metrics = BTreeMap::new();
        // Will be filled after result is created
        Some((public_state_hash, event_digest, metrics))
    } else {
        None
    };

    let result = state.finish(chain);

    // Emit trace digest at match end
    if let Some(trace) = &ctx.trace {
        if let Some((public_state_hash, event_digest, mut metrics)) = trace_digest {
            metrics.insert(
                "possession_home".to_string(),
                f64::from(result.stats.possession.0),
            );
            metrics.insert(
                "possession_away".to_string(),
                f64::from(result.stats.possession.1),
            );
            metrics.insert("shots_home".to_string(), f64::from(result.stats.shots.0));
            metrics.insert("shots_away".to_string(), f64::from(result.stats.shots.1));
            metrics.insert("goals_home".to_string(), f64::from(result.stats.goals.0));
            metrics.insert("goals_away".to_string(), f64::from(result.stats.goals.1));

            trace.lock().unwrap().on_match_end(TraceDigest {
                public_state_hash,
                event_digest,
                metrics,
            });
        }
    }

    result
}

/// The most ticks a kick of the shoot-out may take: thirty seconds, far
/// longer than any kick (Law 10: the kick is completed when the ball
/// stops, goes out or is played by another).
const KICK_TICKS: u64 = 300;

/// The penalty shoot-out (Law 10, 2026/27): five kicks each, taken
/// alternately, by different players in the order each team chose, until
/// one team has scored more than the other could reach; then one kick each
/// until one scores and the other does not. Each kick is a penalty of the
/// match: the kicker strikes, the keeper reads. The team that won the toss
/// kicks first (`Match.tosses`); its goals are not the match's.
fn shootout(
    state: &mut MatchState,
    (ctx, live): (&mut MatchContext<'_>, &mut ds_model::Match),
    start: u64,
    rec: &mut Recorder<'_>,
) -> (u8, u8) {
    let (first_home, orders) = {
        let mut now = on_live(ctx, live);
        let n = state
            .on_pitch_count(&now, true)
            .min(state.on_pitch_count(&now, false));
        let first_home = crate::rules::shootout_first_home(&now.match_.tosses);
        let orders = [
            state.shootout_order(&mut now, first_home, n),
            state.shootout_order(&mut now, !first_home, n),
        ];
        (first_home, orders)
    };
    // Index 0 kicks first, 1 second.
    let mut goals = [0u8, 0u8];
    let mut kicks = [0usize, 0usize];
    let result = |g: [u8; 2]| {
        let [first, second] = g;
        if first_home {
            (first, second)
        } else {
            (second, first)
        }
    };
    let mut t = start;
    loop {
        for side in 0..2 {
            let home = (side == 0) == first_home;
            let order = &orders[side];
            let Some(&kicker) = order.get(kicks[side] % order.len().max(1)) else {
                return result(goals);
            };
            let before = state.tally();
            state.place_shootout_kick(&mut on_live(ctx, live), t, home, kicker);
            let mut struck = false;
            let told = ctx.chain.events().len();
            for _ in 0..KICK_TICKS {
                step(state, ctx, live, t, rec);
                t += 1;
                struck |= state.ball_left(kicker);
                // Completed (Law 10): saved, in, out, or played by another.
                let ended = ctx.chain.events()[told..]
                    .iter()
                    .any(|e| crate::rules::shootout_kick_event_done(e, kicker));
                if ended || state.tally().0 != before.0 || state.shootout_kick_done(kicker, struck)
                {
                    break;
                }
            }
            if state.tally().0 != before.0 {
                goals[side] = goals[side].saturating_add(1);
            }
            state.restore_tally(before);
            kicks[side] += 1;
            // Decided within the five: one side cannot be reached any more.
            if crate::rules::shootout_unreachable(goals, kicks) {
                return result(goals);
            }
        }
        if crate::rules::shootout_after_five(goals, kicks) {
            return result(goals);
        }
    }
}

/// Runs one half from `start_tick`. Returns the tick after the half, i.e.
/// the start of the next phase.
///
/// Phase 1: regulation (`0 -> 45'`). Phase 2: fixed point on the stoppage
/// time, extending the half until the new events add no contribution.
fn run_half(
    state: &mut MatchState,
    (ctx, live): (&mut MatchContext<'_>, &mut ds_model::Match),
    start_tick: u64,
    half: Half,
    tps: u64,
    table: &StoppageTime,
    rec: &mut Recorder<'_>,
) -> u64 {
    let regulation_ticks = u64::from(half.regulation_minutes()) * 60 * tps;
    let regulation_end = start_tick + regulation_ticks;

    let mut t = start_tick;
    while t < regulation_end {
        step(state, ctx, live, t, rec);
        t += 1;
    }

    let mut rec_secs = stoppage_seconds(ctx, half, table);
    loop {
        let extra_end = regulation_end + rec_secs * tps;
        while t < extra_end {
            step(state, ctx, live, t, rec);
            t += 1;
        }
        let new_rec = stoppage_seconds(ctx, half, table);
        if new_rec == rec_secs {
            break;
        }
        if new_rec > GUARD_MINUTES * 60 {
            debug_assert!(false, "divergent engine: recovery {new_rec}s in {half:?}");
            // Release: clamp and run the remaining clamped ticks, then stop.
            rec_secs = GUARD_MINUTES * 60;
            let clamped_end = regulation_end + rec_secs * tps;
            while t < clamped_end {
                step(state, ctx, live, t, rec);
                t += 1;
            }
            break;
        }
        rec_secs = new_rec;
    }
    t
}

/// Total stoppage contribution for the events of one half, in seconds.
fn stoppage_seconds(ctx: &MatchContext<'_>, half: Half, table: &StoppageTime) -> u64 {
    let events: Vec<_> = ctx
        .chain
        .events()
        .iter()
        .filter(|e| e.half == half)
        .cloned()
        .collect();
    u64::from(stoppage_for(&events, table))
}

#[cfg(test)]
mod tests {
    use crate::context::MatchConfig;
    use crate::driver::simulate_from_seed;
    use ds_fixtures::match_fixture;
    use ds_stats::Half;

    /// Stoppage per half does not exceed ten minutes (600 seconds).
    /// Runs seeds 42–51 and checks both halves.
    #[test]
    fn stoppage_per_half_does_not_exceed_ten_minutes() {
        const MAX_STOPPAGE_SECS: u64 = 600;
        ds_fixtures::each_seed(42..52, |seed| {
            let m = match_fixture(seed).expect("fixture");
            let r = simulate_from_seed(&m, seed, MatchConfig::default());
            for half in [Half::First, Half::Second] {
                // The stoppage is computed via stoppage_for on the half's events
                let table = crate::balance::StoppageTime::load();
                let events: Vec<_> = r
                    .events
                    .events()
                    .iter()
                    .filter(|e| e.half == half)
                    .cloned()
                    .collect();
                let stoppage_secs = u64::from(crate::balance::stoppage_for(&events, &table));
                assert!(
                    stoppage_secs <= MAX_STOPPAGE_SECS,
                    "seed {seed} {half:?} stoppage {stoppage_secs}s exceeds {MAX_STOPPAGE_SECS}s"
                );
            }
        });
    }
}
