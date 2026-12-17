//! Trace diagnostics: coupling between launched actions and resolutions.
//!
//! One reusable checker, [`assert_trace_invariants`], holds the contract of
//! the trace (ADR-123): every launched action resolves exactly once, no
//! orphan or duplicate resolution, no `Error` outcome, and every option
//! links to an offered zone of the same target. The tests below exercise it
//! on normal play, on the shoot-out and on a foul, and pin the serialised
//! schema to an allowlist so a new internal field cannot leak into the trace.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use ds_fixtures::match_fixture;
use ds_match::{
    DecisionRecord, ExecutionRecordV2, MatchConfig, MatchResult, ResolutionOutcome, ResolvedRecord,
    TraceDigest, TraceSink, simulate_from_seed_with_trace,
};
use ds_model::Match;
use ds_stats::Half;

#[derive(Default)]
struct Capture {
    decisions: Vec<DecisionRecord>,
    executions: Vec<ExecutionRecordV2>,
    resolved: Vec<ResolvedRecord>,
    digest: Option<TraceDigest>,
}

struct CaptureSink(Arc<Mutex<Capture>>);

impl TraceSink for CaptureSink {
    fn on_decision(&mut self, record: DecisionRecord) {
        self.0.lock().expect("trace lock").decisions.push(record);
    }

    fn on_execution(&mut self, record: ExecutionRecordV2) {
        self.0.lock().expect("trace lock").executions.push(record);
    }

    fn on_resolved(&mut self, record: ResolvedRecord) {
        self.0.lock().expect("trace lock").resolved.push(record);
    }

    fn on_match_end(&mut self, digest: TraceDigest) {
        self.0.lock().expect("trace lock").digest = Some(digest);
    }
}

fn capture_match(match_: &Match, seed: u64) -> (Capture, MatchResult) {
    let capture = Arc::new(Mutex::new(Capture::default()));
    let sink: Arc<Mutex<Box<dyn TraceSink>>> =
        Arc::new(Mutex::new(Box::new(CaptureSink(capture.clone()))));
    let result = simulate_from_seed_with_trace(match_, seed, MatchConfig::default(), Some(sink));
    let mut guard = capture.lock().expect("trace lock");
    let captured = Capture {
        decisions: std::mem::take(&mut guard.decisions),
        executions: std::mem::take(&mut guard.executions),
        resolved: std::mem::take(&mut guard.resolved),
        digest: guard.digest.take(),
    };
    drop(guard);
    (captured, result)
}

fn capture_seed(seed: u64) -> Capture {
    let match_ = match_fixture(seed).expect("fixture");
    capture_match(&match_, seed).0
}

fn capture_seed42() -> Capture {
    capture_seed(42)
}

fn capture_seed50() -> Capture {
    capture_seed(50)
}

/// The launch tick of every action whose execution is `launched`, keyed by
/// `action_id`. `carried` executions are not launched and have no resolution.
fn launched_ticks(capture: &Capture) -> BTreeMap<&str, u64> {
    capture
        .executions
        .iter()
        .filter(|e| e.execution.outcome == "launched")
        .map(|e| (e.action_id.as_str(), e.tick))
        .collect()
}

/// The contract of the trace (ADR-123), checked on one captured match.
///
/// Panics with the first violation, so the message names what broke.
fn assert_trace_invariants(capture: &Capture) {
    let launched = launched_ticks(capture);
    let launched_count = capture
        .executions
        .iter()
        .filter(|e| e.execution.outcome == "launched")
        .count();
    assert_eq!(
        launched.len(),
        launched_count,
        "an action_id was launched more than once"
    );

    let mut resolved: BTreeMap<&str, usize> = BTreeMap::new();
    for record in &capture.resolved {
        assert_ne!(
            record.outcome,
            ResolutionOutcome::Error,
            "an internal-inconsistency resolution was emitted: {}",
            record.action_id
        );
        let Some(launched_at) = launched.get(record.action_id.as_str()) else {
            panic!(
                "resolution references an unknown action: {}",
                record.action_id
            );
        };
        assert!(
            record.tick >= *launched_at,
            "action {} resolved at {} before its launch at {}",
            record.action_id,
            record.tick,
            launched_at
        );
        *resolved.entry(record.action_id.as_str()).or_default() += 1;
    }
    for (action_id, count) in &resolved {
        assert_eq!(*count, 1, "action {action_id} resolved more than once");
    }
    for action_id in launched.keys() {
        assert_eq!(
            resolved.get(action_id).copied(),
            Some(1),
            "launched action never resolved: {action_id}"
        );
    }

    for decision in &capture.decisions {
        let zones: BTreeMap<&str, &ds_match::trace::OfferedZone> = decision
            .offered_zones
            .iter()
            .map(|zone| (zone.offer_id.as_str(), zone))
            .collect();
        assert_eq!(
            zones.len(),
            decision.offered_zones.len(),
            "offered zone ids must be unique within a decision"
        );
        for zone in &decision.offered_zones {
            assert_ne!(zone.offered_by, decision.actor);
            assert_ne!(zone.offered_by_role, "");
        }
        for option in &decision.options {
            let Some(offer_id) = option.offer_id.as_deref() else {
                continue;
            };
            let zone = zones.get(offer_id).unwrap_or_else(|| {
                panic!("option links to an offer absent from offered_zones: {offer_id}")
            });
            assert_eq!(
                Some(zone.offered_by),
                option.target,
                "option link must match the offered target"
            );
            assert!(
                option.kind.starts_with("Pass(") || option.kind.starts_with("Loft("),
                "only pass/loft options may derive from an offered zone: {}",
                option.kind
            );
        }
    }
}

#[test]
fn every_launched_action_has_exactly_one_resolution() {
    assert_trace_invariants(&capture_seed42());
}

#[test]
fn offer_ids_link_only_to_matching_target_offers() {
    let capture = capture_seed50();
    let mut linked_options = 0;
    for decision in &capture.decisions {
        for option in &decision.options {
            if option.offer_id.is_some() {
                linked_options += 1;
            }
        }
    }
    assert!(
        linked_options > 0,
        "expected at least one pass option linked to a matching offer"
    );
    assert_trace_invariants(&capture);
}

#[test]
fn a_received_pass_resolves_the_launched_action() {
    let capture = capture_seed42();
    let launched = launched_ticks(&capture);
    let received: Vec<&ResolvedRecord> = capture
        .resolved
        .iter()
        .filter(|r| r.outcome == ResolutionOutcome::Received)
        .collect();
    assert!(
        !received.is_empty(),
        "at least one received pass must emit a resolved record"
    );
    for record in &received {
        assert!(
            launched.contains_key(record.action_id.as_str()),
            "a received resolution must reference a launched action: {}",
            record.action_id
        );
    }
}

/// A cup tie of this seed goes to the shoot-out (`extra_time.rs`). Every kick
/// is a shot launched after the last whistle of normal play; the trace must
/// couple each to exactly one resolution, including the kicks that end the
/// tie.
#[test]
fn shootout_kicks_are_launched_and_resolved() {
    const SHOOTOUT_SEED: u64 = 45;
    let mut match_ = match_fixture(SHOOTOUT_SEED).expect("fixture");
    match_.rules.extra_time = true;
    match_.rules.penalty_shootout = true;
    let (capture, result) = capture_match(&match_, SHOOTOUT_SEED);
    assert!(
        result.shootout.is_some(),
        "seed {SHOOTOUT_SEED} must reach a shoot-out"
    );
    let shootout_start = result
        .events
        .events()
        .iter()
        .filter(|event| event.half == Half::Shootout)
        .map(|event| event.created_at.raw())
        .min()
        .expect("the shoot-out emits events");
    let kicks = capture
        .executions
        .iter()
        .filter(|e| e.execution.outcome == "launched" && e.tick >= shootout_start)
        .count();
    assert!(
        kicks > 0,
        "the shoot-out must launch its kicks into the trace"
    );
    assert_trace_invariants(&capture);
}

/// The serialised schema, pinned. A new field anywhere in the trace records
/// that is not in this list fails the test: the guard against a Plane A leak
/// by a name the old `hidden`/`latents` blacklist never saw.
const TRACE_SCHEMA_KEYS: &[&str] = &[
    // DecisionRecord
    "decision_id",
    "seed",
    "possession_seq",
    "tick",
    "actor",
    "side",
    "perception",
    "offered_zones",
    "options",
    "choice",
    "chosen_option_id",
    // PublicPerceivedScene
    "actor_position",
    "positions",
    "goal",
    "own_goal",
    "ball",
    "teammates",
    "opponents",
    "keeper",
    "carry_room",
    "ball_status",
    "ball_foot",
    "ground_keep",
    "runs",
    "level_share",
    "reception",
    // CarryRoom
    "can_carry",
    // PublicReceptionReckoning
    "reading",
    "control_radius_cm",
    "first_touch",
    "heights",
    "intesa",
    "aerial",
    "ball_reach",
    "pass_miss_by_mate",
    // OfferedZone
    "offer_id",
    "x_cm",
    "y_cm",
    "radius_cm",
    "offered_by_role",
    "offered_by",
    // OptionRecord
    "option_id",
    "kind",
    "target",
    "geometric",
    "visibility",
    "admission_reason",
    "admitted",
    // ChoiceRecord
    // (option_id, kind, target already listed)
    // ExecutionRecordV2
    "action_id",
    "execution",
    // ExecutionRecord
    "receiver",
    "outcome",
    "distance_cm",
    "duration_ticks",
    "delivery_type",
    "cross",
    "aerial_duel",
    // CrossRecord
    "cross_attempted",
    "cross_completed",
    // AerialDuelRecord
    "aerial_delivery",
    "duel_contested",
    "delivery_side",
    "duel_won_by_delivery_side",
];

/// Collects the field names of every object, skipping map keys (player ids,
/// which serialise as `slot:generation` and are data, not schema).
fn collect_keys(value: &serde_json::Value, out: &mut BTreeSet<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                if !key.contains(':') {
                    out.insert(key.clone());
                }
                collect_keys(child, out);
            }
        }
        serde_json::Value::Array(items) => {
            for child in items {
                collect_keys(child, out);
            }
        }
        _ => {}
    }
}

#[test]
fn the_trace_schema_has_no_field_outside_the_allowlist() {
    let capture = capture_seed42();
    let mut keys = BTreeSet::new();
    for record in &capture.decisions {
        collect_keys(
            &serde_json::to_value(record).expect("decision json"),
            &mut keys,
        );
    }
    for record in &capture.executions {
        collect_keys(
            &serde_json::to_value(record).expect("execution json"),
            &mut keys,
        );
    }
    for record in &capture.resolved {
        collect_keys(
            &serde_json::to_value(record).expect("resolved json"),
            &mut keys,
        );
    }
    let allowed: BTreeSet<&str> = TRACE_SCHEMA_KEYS.iter().copied().collect();
    let unexpected: Vec<&String> = keys
        .iter()
        .filter(|k| !allowed.contains(k.as_str()))
        .collect();
    assert!(
        unexpected.is_empty(),
        "trace leaked fields outside the allowlist: {unexpected:?}"
    );
}
