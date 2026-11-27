//! The engine's side: play matches from their seeds with the fixture
//! squads and the default configuration, as `ds-demo` does, and count the
//! same [`Metric`]s from the event chain.

use std::collections::BTreeMap;

use ds_core::ids::ActorId;
use ds_match::MatchConfig;
use ds_stats::{EventType, Half, MatchEvent};

use crate::{MatchCounts, Metric};

/// Plays the match of `seed` and counts it.
///
/// # Errors
/// When the fixture squads cannot be built for `seed`.
pub fn play(seed: u64) -> Result<MatchCounts, String> {
    let m = ds_fixtures::match_fixture(seed)?;
    let result = ds_match::simulate_from_seed(&m, seed, MatchConfig::default());
    let mut c = count(result.events.events());
    c.add(
        Metric::Goals,
        f64::from(result.score.home) + f64::from(result.score.away),
    );
    Ok(c)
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

/// The counts of one match's events (the goals come from the score).
#[must_use]
pub fn count(events: &[MatchEvent]) -> MatchCounts {
    let mut c = MatchCounts::default();
    let mut on_its_way = false;
    for e in events {
        count_one(&mut c, e, &mut on_its_way);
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
#[must_use]
pub fn count_by_actor(events: &[MatchEvent]) -> BTreeMap<ActorId, MatchCounts> {
    let mut total = MatchCounts::default();
    let mut per_actor: BTreeMap<ActorId, MatchCounts> = BTreeMap::new();
    let mut on_its_way = false;
    for e in events {
        let before: Vec<(Metric, f64)> = Metric::ALL.iter().map(|&m| (m, total.get(m))).collect();
        count_one(&mut total, e, &mut on_its_way);
        if let Some(actor) = e.actor {
            let c = per_actor.entry(actor).or_default();
            if e.event_type == EventType::Goal && !flag(e, "own_goal") {
                c.add(Metric::Goals, 1.0);
            }
            for (m, value) in before {
                let change = total.get(m) - value;
                if change != 0.0 {
                    c.add(m, change);
                }
            }
        }
    }
    per_actor
}

fn count_one(c: &mut MatchCounts, e: &MatchEvent, on_its_way: &mut bool) {
    // The last shot, while it is still on its way on target: a shot an
    // outfield player blocks is off target, as Wyscout and StatsBomb count
    // it (2026-11-16; before, a blocked shot aimed inside the goal counted
    // on target).
    if e.event_type == EventType::Block && e.fields.get("pass").is_none() && *on_its_way {
        c.add(Metric::ShotsOnTarget, -1.0);
        *on_its_way = false;
    }
    match e.event_type {
        EventType::Shot => {
            c.add(Metric::Shots, 1.0);
            *on_its_way = flag(e, "on_target");
            if *on_its_way {
                c.add(Metric::ShotsOnTarget, 1.0);
            }
        }
        EventType::Penalty => c.add(Metric::Penalties, 1.0),
        EventType::Pass => {
            c.add(Metric::Passes, 1.0);
            if flag(e, "complete") {
                c.add(Metric::PassesAccurate, 1.0);
            }
            // A cross is a pass with its qualifier (ADR-072): before,
            // the dead `EventType::Cross` was counted, always 0.
            if flag(e, "cross") {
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
        EventType::Dribble => c.add(Metric::TakeOnsWon, 1.0),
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
        EventType::HalfTime => c.add(Metric::StoppageFirstHalf, (minutes(e) - 45.0).max(0.0)),
        EventType::FullTime if e.half == Half::Second => {
            c.add(Metric::StoppageSecondHalf, (minutes(e) - 45.0).max(0.0));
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
        let ev = &*SEED42;
        let saves = ev
            .iter()
            .filter(|e| e.event_type == EventType::Save)
            .count();
        let claims = ev
            .iter()
            .filter(|e| e.event_type == EventType::Save && flag(e, "claim"))
            .count();
        #[allow(clippy::cast_precision_loss)]
        let (expected, total) = ((saves - claims) as f64, saves as f64);
        assert!(claims > 0, "the seed has a claim to tell apart");
        assert!((count(ev).get(Metric::Saves) - expected).abs() < 1e-9);
        assert!(count(ev).get(Metric::Saves) < total);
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

    /// A shot an outfield player blocks is off target, as the real data
    /// count it (2026-11-16).
    #[test]
    fn a_blocked_shot_is_off_target() {
        let ev = &*SEED42;
        let on = ev
            .iter()
            .filter(|e| e.event_type == EventType::Shot && flag(e, "on_target"))
            .count();
        let blocked_on = ev
            .windows(2)
            .filter(|w| {
                w[0].event_type == EventType::Shot
                    && flag(&w[0], "on_target")
                    && w[1].event_type == EventType::Block
                    && w[1].fields.get("pass").is_none()
            })
            .count();
        #[allow(clippy::cast_precision_loss)]
        let expected = (on - blocked_on) as f64;
        assert!(count(ev).get(Metric::ShotsOnTarget) <= expected + 1e-9);
        assert!(count(ev).get(Metric::ShotsOnTarget) >= 0.0);
    }

    /// Per-player counts partition the event counts: every change a rule
    /// makes belongs to the actor who caused it, except the two whistle
    /// minutes, which belong to nobody (ADR-116's actor filter). Goals are
    /// a score, not an event count; `the_scorers_explain_the_score` covers them.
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
            assert!((sum - total.get(m)).abs() < 1e-9, "{}", m.key());
        }
        for c in by.values() {
            assert!(c.get(Metric::StoppageFirstHalf).abs() < 1e-9);
            assert!(c.get(Metric::StoppageSecondHalf).abs() < 1e-9);
        }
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
