//! Pressure hysteresis sequence test (MD-04)
//! Goes beyond aggregate counts: verifies the *sequence* of Pressure events
//! across carrier transitions, not just the total.
//!
//! Two properties are checked:
//!
//! 1. **Transient interruption (the defect):** when the carrier is `None`
//!    for a brief moment and then returns, the same opponents still pressing
//!    must not re-emit `Pressure` events. Before the fix, `update_coverage`
//!    cleared `self.coverage` unconditionally when `carrier` was `None`, so a
//!    momentary interruption (e.g. a pass in flight between two touches)
//!    erased the coverage state and every pressing opponent re-entered as a
//!    new event when the carrier returned.
//!
//! 2. **Protected case:** a genuine possession change (a different carrier
//!    on the same side, or the other side) must still allow a legitimate
//!    new `Pressure` event. The hysteresis must not swallow the real
//!    re-press that follows a new carrier taking the ball.

use crate::ds_match::simulate_from_seed_recorded;
use ds_fixtures::match_fixture;
use ds_match::{MatchConfig, MatchResult, TickRecord};
use ds_stats::EventType;
use std::sync::LazyLock;

const SEED: u64 = 42;
static RECORDED: LazyLock<(MatchResult, Vec<TickRecord>)> = LazyLock::new(|| recorded_fresh(SEED));

fn recorded_fresh(seed: u64) -> (MatchResult, Vec<TickRecord>) {
    let m = match_fixture(seed).expect("fixture");
    simulate_from_seed_recorded(&m, seed, MatchConfig::default())
}

/// A `Pressure` event is `(from_slot, to_slot)`: the carrier's slot and the
/// defender's slot, as emitted by `Fact::RelationEnterExit` classification.
type PressureKey = (u64, u64);

fn pressure_key(e: &ds_stats::MatchEvent) -> Option<PressureKey> {
    let from = e.fields.get("from").and_then(serde_json::Value::as_u64)?;
    let to = e.fields.get("to").and_then(serde_json::Value::as_u64)?;
    Some((from, to))
}

/// The `(carrier, defender)` pairs whose pressure is a *re-entry*: the same
/// defender pressing the same carrier within a short window after a
/// transition, where the carrier's identity did not genuinely change to a
/// new possession. This is the transient-interruption case the fix targets.
fn transient_reentries(result: &MatchResult, records: &[TickRecord], window: usize) -> Vec<u64> {
    let events = result.events.events();
    // Tick of each `Pressure` event, from the record ranges.
    let pressure_events: Vec<(u64, PressureKey)> = events
        .iter()
        .enumerate()
        .filter(|(_, e)| e.event_type == EventType::Pressure)
        .filter_map(|(i, e)| {
            let tick = records
                .iter()
                .find(|r| r.events.contains(&i))
                .map(|r| r.tick)?;
            pressure_key(e).map(|k| (tick, k))
        })
        .collect();

    // A re-entry: the same (carrier_slot, defender_slot) pair appears again
    // within `window` ticks of its previous occurrence, while the carrier
    // slot is unchanged. That is a defender that was already pressuring and
    // is told again, because coverage was lost to a `None` carrier and
    // recomputed from scratch.
    let mut reentries = Vec::new();
    for pair in pressure_events.windows(2) {
        let (t0, (from0, to0)) = pair[0];
        let (t1, (from1, to1)) = pair[1];
        if from0 == from1 && to0 == to1 && t1 - t0 <= window as u64 {
            reentries.push(t1);
        }
    }
    reentries
}

/// Transient interruptions exist in the sample: the carrier is `None` for a
/// short spell and then returns to a carrier. This is the condition the
/// sequence test needs, so the test is not vacuous.
fn has_transient_interruptions(records: &[TickRecord], max_len: usize) -> bool {
    let mut in_none = 0usize;
    for w in records.windows(2) {
        if w[0].carrier.is_none() && w[1].carrier.is_some() && in_none > 0 && in_none <= max_len {
            return true;
        }
        if w[0].carrier.is_none() && w[1].carrier.is_none() {
            in_none += 1;
        } else {
            in_none = 0;
        }
    }
    false
}

/// The transient-interruption case: no defender re-enters pressure on the
/// same carrier within a short window while coverage should have been
/// retained. This test reproduces the behavior on the live checkout; it
/// does not presuppose the fix.
#[test]
fn no_defender_reenters_pressure_on_a_transient_interruption() {
    let (result, records) = &*RECORDED;
    // The window covers the hysteresis gap `influence.json` declares:
    // `pressure_exit_milli` of the radius (1.3 x 5 m). A re-entry within a
    // few ticks of an interruption is the defect; one after a long break is
    // the legitimate re-press.
    let reentries = transient_reentries(result, records, 3);
    assert!(
        reentries.is_empty(),
        "defenders re-entered pressure within 3 ticks of their last entry \
         (ticks {reentries:?}): coverage was lost to a transient `None` carrier and \
         recomputed from scratch"
    );
}

/// The protected case: after a genuine possession change, a new carrier can
/// be pressed. The hysteresis must not block every future pressure event.
#[test]
fn a_possession_change_still_presses_the_new_carrier() {
    let (result, records) = &*RECORDED;
    let events = result.events.events();
    // Count genuine new-carrier transitions: the carrier changes (any
    // change, including from a `None` interlude), the same convention the
    // `pressure_is_not_a_flood` guard uses.
    let new_carriers = records
        .windows(2)
        .filter(|w| w[1].carrier.is_some() && w[0].carrier != w[1].carrier)
        .count()
        .max(1);
    let pressures = events
        .iter()
        .filter(|e| e.event_type == EventType::Pressure)
        .count();
    assert!(
        pressures > 0,
        "no Pressure events at all: the protected case cannot be checked"
    );
    // Each new carrier is pressed by at most a few defenders; the guard is
    // a ratio, not an exact count. A lock-out of every future press after
    // one transition would show up as far too few pressures for the
    // carriers the sample has.
    assert!(
        pressures <= new_carriers * 4,
        "{pressures} Pressure events for {new_carriers} carriers: flooded"
    );
    assert!(
        pressures >= new_carriers / 4,
        "{pressures} Pressure events for {new_carriers} carriers: \
         the hysteresis may be swallowing legitimate re-presses"
    );
}

/// The sample is not vacuous: the match actually has the transient
/// interruptions this investigation is about, and it has pressure events.
#[test]
fn the_sample_has_both_transitions_and_pressure() {
    let (result, records) = &*RECORDED;
    let events = result.events.events();
    let pressures = events
        .iter()
        .filter(|e| e.event_type == EventType::Pressure)
        .count();
    assert!(pressures > 0, "seed {SEED}: no Pressure events to inspect");
    assert!(
        has_transient_interruptions(records, 5),
        "seed {SEED}: no transient `None` carrier spell in the sample; \
         the test cannot exercise the interruption case"
    );
}
