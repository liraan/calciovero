//! Extra time (Laws 7 and 10, plan L0-CLOSE 10h): when the competition
//! asks for a winner and the score is level after 90 minutes, two periods
//! of 15 minutes are played, each with its stoppage time.
//!
//! The three tests need three different matches: level at 90', a winner at
//! 90', level after extra time. Each one used to find its own seed by hand,
//! in a `for` loop on one thread, and the penalty test played *two* matches
//! per seed (the cup and the friendly) before it could look at either.
//! `first_seed` walks the range a wave of cores at a time and stops at the
//! seed the test needs, so the matches after it are never played.

use crate::ds_match::simulate_from_seed;
use ds_fixtures::match_fixture;
use ds_match::{MatchConfig, MatchResult};
use ds_model::Match;
use ds_stats::{EventType, Half};

/// A level and a decisive friendly of the range under SIM 236, found once
/// with `ds_fixtures::first_seed`. Asserted below, so a change in the engine
/// fails here instead of silently scanning again.
const LEVEL_AT_90_SEED: u64 = 49;
const DECIDED_AT_90_SEED: u64 = 42;

/// A SIM 236 shoot-out whose kicks are all shots (Law 10/14), found on real
/// matches: the golden's first shoot-out seed is the same as its cup seed.
const SHOOTOUT_KICKS_SEED: u64 = 49;

/// The same fixture, as a cup tie: extra time is asked for.
fn cup(seed: u64) -> Match {
    let mut m = match_fixture(seed).expect("fixture");
    m.rules.extra_time = true;
    m
}

/// The cup tie that also asks for the shoot-out (Law 10).
fn cup_with_shootout(seed: u64) -> Match {
    let mut m = cup(seed);
    m.rules.penalty_shootout = true;
    m
}

/// The friendly of a seed: it ends at 90', and it never has a shoot-out.
fn friendly(seed: u64) -> MatchResult {
    simulate_from_seed(
        &match_fixture(seed).expect("fixture"),
        seed,
        MatchConfig::default(),
    )
}

/// The cup tie of a seed, played.
fn play_cup(seed: u64) -> MatchResult {
    simulate_from_seed(&cup(seed), seed, MatchConfig::default())
}

/// The cup tie with the shoot-out, played.
fn play_cup_with_shootout(seed: u64) -> MatchResult {
    simulate_from_seed(&cup_with_shootout(seed), seed, MatchConfig::default())
}

const fn level(r: &MatchResult) -> bool {
    r.score.home == r.score.away
}

/// The half of the last `FullTime` event, if the match reached one. A cup
/// tie tells the ninety-minute boundary and then the final one (T14-bis).
fn full_time(r: &MatchResult) -> Option<Half> {
    r.events
        .events()
        .iter()
        .rfind(|e| e.event_type == EventType::FullTime)
        .map(|e| e.half)
}

/// P1: a cup match level at 90' goes to extra time; the match ends in its
/// second period. The twin: the same match as a friendly ends at 90'.
#[test]
fn a_cup_match_level_at_ninety_goes_to_extra_time() {
    let seed = LEVEL_AT_90_SEED;
    let friendly = friendly(seed);
    assert!(level(&friendly), "seed {seed} is level at 90");
    assert_eq!(full_time(&friendly), Some(Half::Second));
    let cup = play_cup(seed);
    assert_eq!(full_time(&cup), Some(Half::ExtraSecond));
    assert!(
        cup.events
            .events()
            .iter()
            .any(|e| e.half == Half::ExtraFirst && e.event_type == EventType::KickOff)
    );
}

/// T14-bis: the whistle at 90' is told even when extra time follows. The
/// twin is the same seed as a friendly: one whistle, at the end of the
/// second half. The cup tie has two: regular time and the final one.
#[test]
fn the_ninety_minute_whistle_is_told_before_extra_time() {
    let seed = LEVEL_AT_90_SEED;
    let friendly = friendly(seed);
    let friendly_whistles: Vec<_> = friendly
        .events
        .events()
        .iter()
        .filter(|e| e.event_type == EventType::FullTime)
        .map(|e| e.half)
        .collect();
    assert_eq!(friendly_whistles, vec![Half::Second]);
    let cup = play_cup(seed);
    let cup_whistles: Vec<_> = cup
        .events
        .events()
        .iter()
        .filter(|e| e.event_type == EventType::FullTime)
        .map(|e| e.half)
        .collect();
    assert_eq!(cup_whistles, vec![Half::Second, Half::ExtraSecond]);
}

/// P1: a cup match with a winner at 90' ends there.
#[test]
fn a_cup_match_won_at_ninety_ends_there() {
    let seed = DECIDED_AT_90_SEED;
    assert!(!level(&friendly(seed)), "seed {seed} has a winner at 90");
    let r = play_cup(seed);
    assert!(r.events.events().iter().all(|e| e.half != Half::ExtraFirst));
    assert!(
        r.shootout.is_none(),
        "a decisive cup tie has no shoot-out (Law 10)"
    );
}

/// P1 (Law 10): a cup match still level after extra time goes to the
/// penalty shoot-out, which has a winner and does not change the score;
/// a friendly never has one.
#[test]
fn a_cup_match_level_after_extra_time_goes_to_penalties() {
    // Replayed directly instead of scanning: its shoot-out is only kicks,
    // no pass after a save (unlike other shoot-out seeds).
    let seed = SHOOTOUT_KICKS_SEED;
    let r = play_cup_with_shootout(seed);
    let (h, a) = r.shootout.expect("level after extra time: penalties");
    // Every kick of the shoot-out is a shot (Law 10, Law 14).
    let kicks: Vec<_> = r
        .events
        .events()
        .iter()
        .filter(|e| e.half == Half::Shootout)
        .collect();
    assert!(
        kicks.iter().all(|e| e.event_type != EventType::Pass),
        "a kick, never a pass"
    );
    assert!(
        kicks
            .iter()
            .filter(|e| e.event_type == EventType::Shot)
            .count()
            >= 6
    );
    assert_ne!(h, a, "the shoot-out has a winner");
    assert!(r.events.events().iter().any(|e| e.half == Half::Shootout));
    // The twin, on the same seed: the friendly never asks for a shoot-out
    // and never has one. The guard is the rules flag (`simulate.rs`), so
    // the flag is asserted too, not only the outcome.
    assert!(
        !match_fixture(seed).expect("fixture").rules.penalty_shootout,
        "a friendly never asks for a shoot-out"
    );
    assert!(
        friendly(seed).shootout.is_none(),
        "a friendly has no penalties"
    );
}

/// One-off on a SIM bump: re-find the two fixture seeds and update the
/// constants above. Not part of the routine run.
#[test]
#[ignore = "one-off: run only on a SIM_VERSION bump"]
fn fixture_seed_scan() {
    let (level_seed, _) =
        ds_fixtures::first_seed(42..342, friendly, level).expect("a friendly level at 90");
    eprintln!("level seed {level_seed}");
    assert_eq!(level_seed, LEVEL_AT_90_SEED, "update the level seed");
    let (kicks_seed, _) = ds_fixtures::first_seed(42..342, play_cup_with_shootout, |r| {
        let Some((h, a)) = r.shootout else {
            return false;
        };
        let kicks: Vec<_> = r
            .events
            .events()
            .iter()
            .filter(|e| e.half == Half::Shootout)
            .collect();
        kicks.iter().all(|e| e.event_type != EventType::Pass)
            && kicks
                .iter()
                .filter(|e| e.event_type == EventType::Shot)
                .count()
                >= 6
            && h != a
    })
    .expect("a shoot-out of shots only");
    eprintln!("kicks seed {kicks_seed}");
    assert_eq!(kicks_seed, SHOOTOUT_KICKS_SEED, "update the kicks seed");
    let (decided_seed, _) = ds_fixtures::first_seed(42..342, friendly, |r| !level(r))
        .expect("a friendly decided at 90");
    eprintln!("decided seed {decided_seed}");
    assert_eq!(decided_seed, DECIDED_AT_90_SEED, "update the decided seed");
}
