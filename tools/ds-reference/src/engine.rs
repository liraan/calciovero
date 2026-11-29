//! The engine's side: play matches from their seeds with the fixture
//! squads and the default configuration, as `ds-demo` does, and count the
//! same [`Metric`]s from the event chain.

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
    // The last shot, while it is still on its way on target: a shot an
    // outfield player blocks is off target, as Wyscout and StatsBomb count
    // it (2026-11-16; before, a blocked shot aimed inside the goal counted
    // on target).
    let mut on_its_way = false;
    for e in events {
        if e.event_type == EventType::Block && e.fields.get("pass").is_none() && on_its_way {
            c.add(Metric::ShotsOnTarget, -1.0);
            on_its_way = false;
        }
        match e.event_type {
            EventType::Shot => {
                c.add(Metric::Shots, 1.0);
                on_its_way = flag(e, "on_target");
                if on_its_way {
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
    c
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
}
