//! The engine's side: play matches from their seeds with the fixture
//! squads and the default configuration, as `ds-demo` does, and count the
//! same [`Metric`]s from the event chain.

use std::collections::{BTreeMap, HashSet};

use ds_core::ids::ActorId;
use ds_match::MatchConfig;
use ds_match::{BlockHeight, Intention, Width};
use ds_stats::{EventType, Half, MatchEvent};

use crate::{MatchCounts, Metric, Summary, summarise};

/// The fixed tactic grid of DD-122.
///
/// Every block height with every width, declared before measuring (A5-bis)
/// and applied symmetrically to both squads. The same nine tactics serve
/// every metric; a tactic is a tendency the players read, never an act
/// imposed on them.
pub const TACTICS: [Intention; 9] = [
    Intention {
        block: BlockHeight::High,
        width: Width::Narrow,
    },
    Intention {
        block: BlockHeight::High,
        width: Width::Normal,
    },
    Intention {
        block: BlockHeight::High,
        width: Width::Wide,
    },
    Intention {
        block: BlockHeight::Mid,
        width: Width::Narrow,
    },
    Intention {
        block: BlockHeight::Mid,
        width: Width::Normal,
    },
    Intention {
        block: BlockHeight::Mid,
        width: Width::Wide,
    },
    Intention {
        block: BlockHeight::Low,
        width: Width::Narrow,
    },
    Intention {
        block: BlockHeight::Low,
        width: Width::Normal,
    },
    Intention {
        block: BlockHeight::Low,
        width: Width::Wide,
    },
];

/// The min and max of the per-match means under the tactics (DD-122).
/// Diagnostic only: an envelope is a way of reading the game, not a band
/// that fixes a squad's values or a player's choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Envelope {
    /// The smallest per-tactic mean.
    pub low: f64,
    /// The largest per-tactic mean.
    pub high: f64,
}

/// The min and max of the given per-tactic means.
#[must_use]
pub fn envelope(means: impl IntoIterator<Item = f64>) -> Envelope {
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for x in means {
        low = low.min(x);
        high = high.max(x);
    }
    Envelope { low, high }
}

/// Plays the match of `seed` with Mid/Normal, as `match_fixture` sets it.
///
/// # Errors
/// When the fixture squads cannot be built for `seed`.
pub fn play(seed: u64) -> Result<MatchCounts, String> {
    play_intentions(seed, Intention::default(), Intention::default())
}

/// Plays the match of `seed` with a tactic for each side (DD-122). Only the
/// coaches' intentions change: same seed, same eleven, same engine.
///
/// # Errors
/// When the fixture squads cannot be built for `seed`.
pub fn play_with(seed: u64, home: Intention, away: Intention) -> Result<MatchCounts, String> {
    play_intentions(seed, home, away)
}

fn play_intentions(seed: u64, home: Intention, away: Intention) -> Result<MatchCounts, String> {
    let mut m = ds_fixtures::match_fixture(seed)?;
    m.home = m.home.with_intention(home);
    m.away = m.away.with_intention(away);
    let result = ds_match::simulate_from_seed(&m, seed, MatchConfig::default());
    let mut c = count(result.events.events());
    c.add(
        Metric::Goals,
        f64::from(result.score.home) + f64::from(result.score.away),
    );
    Ok(c)
}

/// Plays the fixed grid over the seeds, one summary per tactic in
/// [`TACTICS`] order. Computed once and read by every metric: no tactic is
/// picked for a metric after seeing its number (A5-bis).
///
/// # Errors
/// When a fixture squad cannot be built for a seed, or a tactic thread panics.
#[allow(clippy::needless_collect)] // the collect starts all threads before the first join
pub fn play_grid(first: u64, last: u64) -> Result<Vec<Summary>, String> {
    std::thread::scope(|scope| {
        let running: Vec<_> = TACTICS
            .iter()
            .map(|tactic| {
                scope.spawn(move || -> Result<Summary, String> {
                    let played = (first..=last)
                        .map(|seed| play_with(seed, *tactic, *tactic))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(summarise(&played))
                })
            })
            .collect();
        running
            .into_iter()
            .map(|t| {
                t.join()
                    .unwrap_or_else(|_| Err("a tactic thread panicked".to_owned()))
            })
            .collect()
    })
}

fn flag(e: &MatchEvent, key: &str) -> bool {
    e.fields
        .get(key)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

fn text<'a>(e: &'a MatchEvent, key: &str) -> Option<&'a str> {
    e.fields.get(key).and_then(serde_json::Value::as_str)
}

fn minutes(e: &MatchEvent) -> f64 {
    f64::from(e.timestamp_minute) + f64::from(e.timestamp_second) / 60.0
}

/// The take-ons that won a ground duel, keyed by actor and tick.
///
/// Wyscout's `take_ons_won` is an attacking ground duel won (eventId 1,
/// subEventId 11, tags 503/504 + 703). The engine tells the won contact as
/// a `Dribble`; under a jockey (duels.rs:194-199) it tells no `Duel` at
/// all. A take-on without the duel is not a duel won, so only the
/// dribbles whose actor also won a ground duel on the same tick count.
fn won_duels(events: &[MatchEvent]) -> HashSet<(Option<ActorId>, u64)> {
    events
        .iter()
        .filter(|e| e.half != Half::Shootout)
        .filter(|e| e.event_type == EventType::Duel && !flag(e, "aerial"))
        .filter(|e| {
            !flag(e, "loose")
                && e.fields
                    .get("winner_slot")
                    .and_then(serde_json::Value::as_u64)
                    == match e.actor {
                        Some(ActorId::Player(p)) => Some(u64::from(p.slot())),
                        _ => None,
                    }
        })
        .map(|e| (e.actor, e.created_at.raw()))
        .collect()
}

/// The counts of one match's events (the goals come from the score).
#[must_use]
pub fn count(events: &[MatchEvent]) -> MatchCounts {
    let won = won_duels(events);
    let mut c = MatchCounts::default();
    let mut run = Running::default();
    for e in events {
        count_one(&mut c, e, &won, &mut run);
    }
    c
}

/// The counts attributable to each actor, with [`count`]'s rules.
///
/// The same match-wide state applies: a block by another player still takes
/// the shot off target, and a match boundary (no actor) belongs to nobody.
/// The only extra rule is goals: `count` takes them from the score, while
/// here the `Goal` event tells who scored (one event per score goal, DD-92).
/// Own goals stay own goals, so a player's goals are his, not his team's.
/// Shoot-out kicks are not the match's statistics (Law 10, T14).
/// The pass an opponent cuts out is the passer's failed pass, not the
/// interceptor's: the `Interception` tells him in `from` (RUN 105).
#[must_use]
pub fn count_by_actor(events: &[MatchEvent]) -> BTreeMap<ActorId, MatchCounts> {
    let won = won_duels(events);
    let by_slot: BTreeMap<u64, ActorId> = events
        .iter()
        .filter_map(|e| match e.actor {
            Some(a @ ActorId::Player(p)) => Some((u64::from(p.slot()), a)),
            _ => None,
        })
        .collect();
    let mut total = MatchCounts::default();
    let mut per_actor: BTreeMap<ActorId, MatchCounts> = BTreeMap::new();
    let mut run = Running::default();
    for e in events {
        let before: Vec<(Metric, f64)> = Metric::ALL.iter().map(|&m| (m, total.get(m))).collect();
        count_one(&mut total, e, &won, &mut run);
        // A duel is one per contest for the side, but each of the two men
        // played it (Wyscout's per-player rows, DD?-C): the man it was
        // against has it too. Only the per-player view; the totals above
        // keep one per contest.
        if e.event_type == EventType::Duel {
            if let Some(other) = e
                .fields
                .get("against")
                .and_then(serde_json::Value::as_u64)
                .and_then(|slot| by_slot.get(&slot).copied())
            {
                let m = if flag(e, "aerial") {
                    Metric::AerialDuels
                } else {
                    Metric::GroundDuels
                };
                per_actor.entry(other).or_default().add(m, 1.0);
            }
        }
        if let Some(actor) = e.actor {
            let c = per_actor.entry(actor).or_default();
            if e.event_type == EventType::Goal && e.half != Half::Shootout && !flag(e, "own_goal") {
                c.add(Metric::Goals, 1.0);
            }
            let passer = (e.event_type == EventType::Interception)
                .then(|| e.fields.get("from").and_then(serde_json::Value::as_u64))
                .flatten()
                .and_then(|slot| by_slot.get(&slot).copied());
            for (m, value) in before {
                let change = total.get(m) - value;
                if change == 0.0 {
                    continue;
                }
                match passer {
                    Some(from) if m == Metric::Passes => {
                        per_actor.entry(from).or_default().add(m, change);
                    }
                    _ => per_actor.entry(actor).or_default().add(m, change),
                }
            }
        }
    }
    per_actor
}

/// Whether an event is the first act on the ball after a shot, the one that
/// says what became of it (DD-135). Pressures and the chronicle's tags are
/// not acts on the ball.
const fn shot_settled(t: EventType) -> bool {
    matches!(
        t,
        EventType::Save
            | EventType::Goal
            | EventType::Block
            | EventType::Woodwork
            | EventType::GoalKick
            | EventType::Corner
            | EventType::ThrowIn
            | EventType::Pass
            | EventType::Clearance
            | EventType::Interception
            | EventType::Duel
            | EventType::Tackle
            | EventType::Foul
            | EventType::FreeKick
            | EventType::KickOff
            | EventType::HalfTime
            | EventType::FullTime
    )
}

/// What the counting carries from one event to the next.
#[derive(Debug, Default)]
struct Running {
    /// The last shot, while nothing has yet said what became of it.
    on_its_way: bool,
    /// A restart was given and its kick is still to come: the next pass is
    /// that kick, not open play (Wyscout's crosses are open-play only).
    restart_kick: bool,
    /// The minute of the last recorded act of the half, the way Wyscout's
    /// log ends a half (its last event, never the whistle).
    last_act: f64,
}

/// Whether Wyscout's log would hold a row for this event: the acts on the
/// ball, the fouls and the restarts. The whistles, cards, substitutions,
/// pressures and the engine's derived qualifiers are not rows of their own.
const fn recorded_act(t: EventType) -> bool {
    matches!(
        t,
        EventType::Pass
            | EventType::Shot
            | EventType::Duel
            | EventType::Dribble
            | EventType::Tackle
            | EventType::Foul
            | EventType::Clearance
            | EventType::Interception
            | EventType::Block
            | EventType::Save
            | EventType::Corner
            | EventType::FreeKick
            | EventType::ThrowIn
            | EventType::GoalKick
            | EventType::Penalty
            | EventType::KickOff
    )
}

fn count_one(
    c: &mut MatchCounts,
    e: &MatchEvent,
    won_duels: &HashSet<(Option<ActorId>, u64)>,
    run: &mut Running,
) {
    // Law 10: the shoot-out decides the winner after the whistle. Its
    // kicks are not shots, saves or goals of the match (T14).
    if e.half == Half::Shootout {
        return;
    }
    // DD-135: a shot is on target as the sources count it, by what becomes
    // of the ball: a goal or a keeper's save (Wyscout, StatsBomb). The first
    // act after the shot decides it; a block, the woodwork, a goal kick or
    // any other act says it was not. Before, the engine's `on_target` was
    // read, the point aimed plus the miss judged at the strike, and 29% of
    // those shots ended in a goal kick (`examples/on_target_probe.rs`).
    if run.on_its_way && e.event_type != EventType::Shot && shot_settled(e.event_type) {
        let saved = e.event_type == EventType::Save && !flag(e, "claim");
        if saved || e.event_type == EventType::Goal {
            c.add(Metric::ShotsOnTarget, 1.0);
        }
        run.on_its_way = false;
    }
    let restart_kick = run.restart_kick;
    if matches!(e.event_type, EventType::Pass | EventType::Shot) {
        run.restart_kick = false;
    }
    if matches!(
        e.event_type,
        EventType::Corner
            | EventType::FreeKick
            | EventType::ThrowIn
            | EventType::GoalKick
            | EventType::Penalty
            | EventType::KickOff
    ) {
        run.restart_kick = true;
    }
    if recorded_act(e.event_type) && matches!(e.half, Half::First | Half::Second) {
        run.last_act = minutes(e);
    }
    match e.event_type {
        EventType::Shot => {
            c.add(Metric::Shots, 1.0);
            run.on_its_way = true;
        }
        EventType::Penalty => c.add(Metric::Penalties, 1.0),
        EventType::Pass => {
            c.add(Metric::Passes, 1.0);
            if flag(e, "complete") {
                c.add(Metric::PassesAccurate, 1.0);
            }
            // A cross is a pass with its qualifier (ADR-072), in open play
            // as Wyscout counts it: the kick of a corner or a free kick is
            // its restart, not an open-play cross (DD-128).
            if flag(e, "cross") && !restart_kick {
                c.add(Metric::Crosses, 1.0);
            }
        }
        EventType::Duel => {
            if flag(e, "aerial") {
                c.add(Metric::AerialDuels, 1.0);
            } else {
                c.add(Metric::GroundDuels, 1.0);
            }
        }
        // DD-118: shielding the ball with the body under a press is an
        // offensive duel, not a Wyscout `Dribble`. Only the take-on
        // attempt that wins the contact counts.
        EventType::Dribble
            if won_duels.contains(&(e.actor, e.created_at.raw()))
                && text(e, "kind") != Some("protection") =>
        {
            c.add(Metric::TakeOnsWon, 1.0);
        }
        EventType::Foul => c.add(Metric::Fouls, 1.0),
        EventType::Card => {
            if text(e, "color") == Some("red") {
                c.add(Metric::RedCards, 1.0);
            } else {
                c.add(Metric::YellowCards, 1.0);
            }
        }
        EventType::Corner => c.add(Metric::Corners, 1.0),
        EventType::ThrowIn => c.add(Metric::ThrowIns, 1.0),
        EventType::GoalKick => c.add(Metric::GoalKicks, 1.0),
        EventType::FreeKick => {
            c.add(Metric::FreeKicks, 1.0);
            if text(e, "reason") == Some("offside") {
                c.add(Metric::Offsides, 1.0);
            }
        }
        EventType::Clearance => c.add(Metric::Clearances, 1.0),
        // A pass an opponent takes is told as his `Interception` only:
        // it was a pass, and it failed (2026-11-16; before, the passes
        // and their accuracy left out every intercepted pass).
        EventType::Interception => {
            c.add(Metric::Interceptions, 1.0);
            // A cut-out restart kick is still one event in the report:
            // the engine does not tell it twice, so do not count it twice.
            if !flag(e, "restart") {
                c.add(Metric::Passes, 1.0);
            }
        }
        // A keeper who claims a cross has not saved a shot: counting him
        // made saves outnumber shots on target (DD-46).
        EventType::Save if !flag(e, "claim") => c.add(Metric::Saves, 1.0),
        EventType::Goal => {
            if flag(e, "own_goal") {
                c.add(Metric::OwnGoals, 1.0);
            }
        }
        // The half as Wyscout's log ends it: its last recorded act, not the
        // whistle (DD-128; before, the whistle, which the source never has).
        EventType::HalfTime => c.add(Metric::StoppageFirstHalf, (run.last_act - 45.0).max(0.0)),
        EventType::FullTime if e.half == Half::Second => {
            c.add(Metric::StoppageSecondHalf, (run.last_act - 45.0).max(0.0));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    /// The seed-42 event chain, played once. The determinism test below still
    /// calls `play(42)` twice — the second run *is* its assertion — while the
    /// two reading tests borrow these events instead of replaying the match.
    static SEED42: LazyLock<Vec<MatchEvent>> = LazyLock::new(|| {
        let m = ds_fixtures::match_fixture(42).expect("fixture");
        ds_match::simulate_from_seed(&m, 42, MatchConfig::default())
            .events
            .events()
            .to_vec()
    });

    /// A claim is not a save (DD-46): the keeper taking a cross in the area
    /// is still told as `Save`, but it follows no shot. The twin: the same
    /// seed's events, with only the claim flag telling the two apart.
    #[test]
    fn a_keepers_claim_is_not_a_save() {
        // Do not depend on seed 42 happening to produce a claim: take one
        // of its saves and mark only that copy as a claim.
        let ev = &*SEED42;
        let baseline_claims = ev
            .iter()
            .filter(|e| e.event_type == EventType::Save && flag(e, "claim"))
            .count();
        let save = ev
            .iter()
            .find(|e| e.event_type == EventType::Save)
            .expect("seed 42 has a save")
            .clone();
        let mut claimed = save;
        claimed
            .fields
            .as_object_mut()
            .expect("save fields are an object")
            .insert("claim".to_string(), serde_json::json!(true));
        let with_claim: Vec<_> = ev.iter().cloned().chain(std::iter::once(claimed)).collect();
        let saves = with_claim
            .iter()
            .filter(|e| e.event_type == EventType::Save)
            .count();
        let claims = with_claim
            .iter()
            .filter(|e| e.event_type == EventType::Save && flag(e, "claim"))
            .count();
        #[allow(clippy::cast_precision_loss)]
        let (expected, total) = ((saves - claims) as f64, saves as f64);
        assert_eq!(claims, baseline_claims + 1);
        assert!((count(&with_claim).get(Metric::Saves) - expected).abs() < 1e-9);
        assert!(count(&with_claim).get(Metric::Saves) < total);
    }

    #[test]
    fn the_same_seed_gives_the_same_counts() {
        let a = play(42).unwrap();
        let b = play(42).unwrap();
        for m in Metric::ALL {
            assert!((a.get(m) - b.get(m)).abs() < 1e-12, "{}", m.key());
        }
        assert!(a.get(Metric::Passes) > 0.0);
    }

    /// DD-122: the grid is nine different combinations, covering all
    /// blocks with all widths, including the Mid/Normal baseline.
    #[test]
    fn the_grid_has_all_nine_tactics_once() {
        assert_eq!(TACTICS.len(), 9);
        let mut seen = Vec::new();
        for tactic in TACTICS {
            let pair = (tactic.block, tactic.width);
            assert!(!seen.contains(&pair), "duplicate tactic");
            seen.push(pair);
        }
        assert!(seen.contains(&(BlockHeight::High, Width::Narrow)));
        assert!(seen.contains(&(BlockHeight::Low, Width::Wide)));
        assert!(TACTICS.contains(&Intention::default()));
    }

    /// The envelope is the extremes, and adding a tactic inside them does
    /// not narrow it: it never picks a value to fit a band.
    #[test]
    fn the_envelope_is_min_max_and_a_third_tactic_does_not_narrow_it() {
        let two = envelope([100.0, 40.0]);
        assert_eq!(
            two,
            Envelope {
                low: 40.0,
                high: 100.0
            }
        );
        assert_eq!(envelope([100.0, 40.0, 70.0]), two);
    }

    /// The grid is shared: one summary per tactic, and its Mid/Normal entry
    /// is the historical `play` value.
    #[test]
    fn the_grid_is_shared_by_every_metric() {
        let grid = play_grid(42, 42).unwrap();
        assert_eq!(grid.len(), TACTICS.len());
        assert!(grid.iter().all(|s| s.matches == 1));
        let baseline = summarise(&[play(42).unwrap()]);
        for m in Metric::ALL {
            assert_eq!(
                grid[4].stat(m).unwrap().mean,
                baseline.stat(m).unwrap().mean,
                "{}",
                m.key()
            );
        }
    }

    /// Removing a tactic from the fixed grid can shrink an envelope, never
    /// widen it: no subset can make a verdict look better by selection.
    #[test]
    fn dropping_a_tactic_never_widens_the_envelope() {
        let grid = play_grid(42, 42).unwrap();
        for m in Metric::ALL {
            let full = envelope(grid.iter().map(|s| s.stat(m).unwrap().mean));
            for omitted in 0..grid.len() {
                let subset = envelope(
                    grid.iter()
                        .enumerate()
                        .filter(|(i, _)| *i != omitted)
                        .map(|(_, s)| s.stat(m).unwrap().mean),
                );
                assert!(
                    subset.low >= full.low && subset.high <= full.high,
                    "{}",
                    m.key()
                );
            }
        }
    }

    /// A pass an opponent takes is a pass that failed: it counts among the
    /// passes, not among the accurate ones (2026-11-16). The kick of a
    /// restart is told once (SIM 218): when it is cut out, the `Interception`
    /// carries a `restart` flag and is no extra pass.
    #[test]
    fn an_intercepted_pass_is_a_pass() {
        let ev = &*SEED42;
        let of = |t: EventType| ev.iter().filter(|e| e.event_type == t).count();
        let c = count(ev);
        #[allow(clippy::cast_precision_loss)]
        let told = (of(EventType::Pass)
            + ev.iter()
                .filter(|e| e.event_type == EventType::Interception && !flag(e, "restart"))
                .count()) as f64;
        assert!(of(EventType::Interception) > 0);
        assert!((c.get(Metric::Passes) - told).abs() < 1e-9);
    }

    /// The pass an opponent cuts out is counted to the man who passed it,
    /// never to the interceptor (RUN 105): per actor the passes are the
    /// `Pass` events he told plus his passes cut out.
    #[test]
    fn an_intercepted_pass_is_the_passers() {
        let ev = &*SEED42;
        let per = count_by_actor(ev);
        let slot = |a: ActorId| match a {
            ActorId::Player(p) => Some(u64::from(p.slot())),
            ActorId::Referee(_) => None,
        };
        let mut checked = 0;
        for (actor, c) in &per {
            let Some(s) = slot(*actor) else { continue };
            let told = ev
                .iter()
                .filter(|e| e.half != Half::Shootout)
                .filter(|e| e.event_type == EventType::Pass && e.actor == Some(*actor))
                .count();
            let cut = ev
                .iter()
                .filter(|e| e.half != Half::Shootout)
                .filter(|e| e.event_type == EventType::Interception && !flag(e, "restart"))
                .filter(|e| e.fields.get("from").and_then(serde_json::Value::as_u64) == Some(s))
                .count();
            #[allow(clippy::cast_precision_loss)]
            let want = (told + cut) as f64;
            assert!((c.get(Metric::Passes) - want).abs() < 1e-9, "{actor:?}");
            checked += cut;
        }
        assert!(checked > 0);
    }

    /// A won take-on is a won attacking ground duel (Wyscout, DD-84). The
    /// engine tells the jockey take-on as a `Dribble` with no `Duel`
    /// (duels.rs:194-199): same scene, only the duel missing, so it is not a
    /// duel won and must not be counted.
    #[test]
    fn a_take_on_without_the_duel_is_not_a_duel_won() {
        let ev = &*SEED42;
        let key = |e: &MatchEvent| (e.actor, e.created_at.raw());
        let won: HashSet<_> = ev
            .iter()
            .filter(|e| e.event_type == EventType::Duel && !flag(e, "aerial") && !flag(e, "loose"))
            .filter(|e| {
                e.fields
                    .get("winner_slot")
                    .and_then(serde_json::Value::as_u64)
                    == match e.actor {
                        Some(ActorId::Player(p)) => Some(u64::from(p.slot())),
                        _ => None,
                    }
            })
            .map(key)
            .collect();
        let dribble = ev
            .iter()
            .position(|e| e.event_type == EventType::Dribble && won.contains(&key(e)))
            .expect("seed 42 has a won take-on told with its duel");
        let d = key(&ev[dribble]);
        let duel = ev
            .iter()
            .position(|e| e.event_type == EventType::Duel && key(e) == d)
            .expect("the duel at the take-on's tick");
        let before = count(ev).get(Metric::TakeOnsWon);
        let without: Vec<_> = ev
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != duel)
            .map(|(_, e)| e.clone())
            .collect();
        let after = count(&without).get(Metric::TakeOnsWon);
        assert_eq!(before, after + 1.0, "the dribble stays, only the duel goes");
    }

    /// DD-135 twin: the same shot, told on target by its aim both times;
    /// only what follows changes, a save or a goal kick. Saved, it is on
    /// target; out for a goal kick, it is not, as the sources count it.
    #[test]
    fn a_shot_is_on_target_by_what_becomes_of_it() {
        let ev = &*SEED42;
        let mut shot = ev
            .iter()
            .find(|e| e.event_type == EventType::Shot)
            .expect("seed 42 has a shot")
            .clone();
        shot.fields["on_target"] = serde_json::json!(true);
        let after = |t: EventType| {
            let mut e = shot.clone();
            e.event_type = t;
            e.fields = serde_json::json!({});
            e
        };
        let saved = vec![shot.clone(), after(EventType::Save)];
        let wide = vec![shot.clone(), after(EventType::GoalKick)];
        assert_eq!(count(&saved).get(Metric::ShotsOnTarget), 1.0, "saved");
        assert_eq!(
            count(&wide).get(Metric::ShotsOnTarget),
            0.0,
            "out for a goal kick"
        );
    }

    /// DD-118: shielding the ball with the body under a press is an
    /// offensive duel (Wyscout) but not a take-on. Twin: the same won
    /// dribble, told once as a take-on and once as protection.
    #[test]
    fn a_protected_ball_is_not_a_take_on_won() {
        let ev = &*SEED42;
        let mut dribble = ev
            .iter()
            .find(|e| e.event_type == EventType::Dribble)
            .expect("seed 42 has a dribble")
            .clone();
        let mut duel = dribble.clone();
        duel.event_type = EventType::Duel;
        duel.fields = serde_json::json!({ "winner_slot": dribble.actor.and_then(|a| match a {
            ds_core::ids::ActorId::Player(p) => Some(p.slot()),
            ds_core::ids::ActorId::Referee(_) => None,
        }) });
        let baseline = count(ev);
        let mut take_on = ev.clone();
        dribble.fields = serde_json::json!({ "kind": "take_on" });
        take_on.extend([duel.clone(), dribble.clone()]);
        assert!(count(&take_on).get(Metric::TakeOnsWon) > baseline.get(Metric::TakeOnsWon));
        let mut protection = ev.clone();
        dribble.fields = serde_json::json!({ "kind": "protection" });
        protection.extend([duel, dribble]);
        assert!(
            (count(&protection).get(Metric::TakeOnsWon) - baseline.get(Metric::TakeOnsWon)).abs()
                < 1e-12
        );
    }

    /// The shoot-out decides the winner after the whistle: its kicks are
    /// not the match's shots and saves (Law 10, T14). Twin: the same seed's
    /// shot and save told again with only their phase changed.
    #[test]
    fn a_shootout_kick_is_not_a_match_statistic() {
        let ev = &*SEED42;
        let mut shot = ev
            .iter()
            .find(|e| e.event_type == EventType::Shot && flag(e, "on_target"))
            .expect("seed 42 has an on-target shot")
            .clone();
        let mut save = ev
            .iter()
            .find(|e| e.event_type == EventType::Save)
            .expect("seed 42 has a save")
            .clone();
        save.fields = serde_json::json!({});
        let baseline = count(ev);
        let mut in_match = ev.clone();
        in_match.extend([shot.clone(), save.clone()]);
        assert!(count(&in_match).get(Metric::Shots) > baseline.get(Metric::Shots));
        assert!(count(&in_match).get(Metric::Saves) > baseline.get(Metric::Saves));
        shot.half = Half::Shootout;
        save.half = Half::Shootout;
        let mut with_kicks = ev.clone();
        with_kicks.extend([shot, save]);
        let counted = count(&with_kicks);
        for m in Metric::ALL {
            assert!(
                (baseline.get(m) - counted.get(m)).abs() < 1e-12,
                "{}: {} vs {}",
                m.key(),
                baseline.get(m),
                counted.get(m)
            );
        }
    }

    /// Per-player counts partition the event counts: every change a rule
    /// makes belongs to the actor who caused it, except the two whistle
    /// minutes, which belong to nobody (ADR-116's actor filter). Goals are
    /// a score, not an event count; `the_scorers_explain_the_score` covers them.
    /// A duel is the exception by definition (DD?-C, DD-128): one per contest
    /// for the match, but both men played it, so the players' rows add up to
    /// twice the contests.
    #[test]
    fn the_actors_explain_the_match_counts() {
        let ev = &*SEED42;
        let by = count_by_actor(ev);
        let total = count(ev);
        assert!(!by.is_empty());
        for m in Metric::ALL {
            if matches!(
                m,
                Metric::Goals | Metric::StoppageFirstHalf | Metric::StoppageSecondHalf
            ) {
                continue;
            }
            let sum: f64 = by.values().map(|c| c.get(m)).sum();
            // The second man of each duel whose event says who he was.
            let second: usize = match m {
                Metric::AerialDuels | Metric::GroundDuels => ev
                    .iter()
                    .filter(|e| {
                        e.event_type == EventType::Duel
                            && flag(e, "aerial") == (m == Metric::AerialDuels)
                            && e.fields
                                .get("against")
                                .and_then(serde_json::Value::as_u64)
                                .is_some()
                    })
                    .count(),
                _ => 0,
            };
            let second = f64::from(u32::try_from(second).expect("a match's duels fit"));
            assert!(
                (sum - total.get(m) - second).abs() < 1e-9,
                "{}: players {sum}, match {}, second men {second}",
                m.key(),
                total.get(m)
            );
        }
        for c in by.values() {
            assert!(c.get(Metric::StoppageFirstHalf).abs() < 1e-9);
            assert!(c.get(Metric::StoppageSecondHalf).abs() < 1e-9);
        }
    }

    /// One event of seed 42 of this type, as a template to reshape.
    fn one_of(t: EventType) -> MatchEvent {
        SEED42
            .iter()
            .find(|e| e.event_type == t)
            .unwrap_or_else(|| panic!("seed 42 has a {t:?}"))
            .clone()
    }

    fn at(mut e: MatchEvent, half: Half, minute: u8, second: u8) -> MatchEvent {
        e.half = half;
        e.timestamp_minute = minute;
        e.timestamp_second = second;
        e
    }

    /// DD-128 twin: the same crossed pass, once kicked from a corner and once
    /// in open play. Wyscout counts open-play crosses only, so only the
    /// second is a cross (before, both were).
    #[test]
    fn the_corner_kick_is_not_an_open_play_cross() {
        let mut cross = one_of(EventType::Pass);
        cross
            .fields
            .as_object_mut()
            .expect("pass fields")
            .insert("cross".to_owned(), serde_json::json!(true));
        let corner = one_of(EventType::Corner);
        let from_corner = count(&[corner, cross.clone()]);
        let open_play = count(&[cross]);
        assert!(from_corner.get(Metric::Crosses).abs() < 1e-12);
        assert!((open_play.get(Metric::Crosses) - 1.0).abs() < 1e-12);
        assert!((from_corner.get(Metric::Passes) - 1.0).abs() < 1e-12);
    }

    /// DD-128 twin: the half ends, as Wyscout's log ends it, at its last
    /// recorded act, not at the whistle. The same half with a last pass at
    /// 46:30 and the whistle at 47:30 (a substitution between) gives 1.5
    /// minutes after the 45th, not 2.5.
    #[test]
    fn the_half_ends_at_its_last_recorded_act() {
        let pass = at(one_of(EventType::Pass), Half::First, 46, 30);
        let sub = at(one_of(EventType::Substitution), Half::First, 47, 0);
        let whistle = at(one_of(EventType::HalfTime), Half::First, 47, 30);
        let c = count(&[pass, sub, whistle]);
        assert!(
            (c.get(Metric::StoppageFirstHalf) - 1.5).abs() < 1e-9,
            "{}",
            c.get(Metric::StoppageFirstHalf)
        );
    }

    #[test]
    fn the_scorers_explain_the_score() {
        let ev = &*SEED42;
        let by = count_by_actor(ev);
        let scored: f64 = by
            .values()
            .map(|c| c.get(Metric::Goals) + c.get(Metric::OwnGoals))
            .sum();
        let goals = ev
            .iter()
            .filter(|e| e.event_type == EventType::Goal)
            .count();
        #[allow(clippy::cast_precision_loss)]
        let expected = goals as f64;
        assert!((scored - expected).abs() < 1e-9);
    }
}
