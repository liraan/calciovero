//! Trace diagnostic for the decision chain (ADR-123).
//!
//! Records the actor's perceived scene, options, choice and execution
//! without altering the simulation path. The sink is called at the
//! moment of decision and execution from the real path, not reconstructed.

use std::collections::BTreeMap;

use ds_core::ids::PlayerId;
use serde::Serialize;

/// A deterministic, public projection of the scene the actor reads.
///
/// Only fields that are geometrically or publicly observable are included.
/// Latents, Moon values, and derived scores that could reveal them are EXCLUDED.
#[derive(Debug, Clone, Serialize)]
pub struct PublicPerceivedScene {
    /// The actor's position in cm.
    pub actor_position: (i32, i32),
    /// All players' positions in cm, ordered by `PlayerId`.
    pub positions: BTreeMap<PlayerId, (i32, i32)>,
    /// The goal the actor attacks, in cm.
    pub goal: (i32, i32),
    /// The goal he defends, in cm.
    pub own_goal: (i32, i32),
    /// The ball position in cm (x, y, z).
    pub ball: (i32, i32, i32),
    /// Teammate IDs (actor excluded), sorted.
    pub teammates: Vec<PlayerId>,
    /// Opponent IDs, sorted.
    pub opponents: Vec<PlayerId>,
    /// Goalkeeper ID, if in scene.
    pub keeper: Option<PlayerId>,
    /// Whether the actor has room to carry.
    pub carry_room: CarryRoom,
    /// Status of the ball in the scene (mutually exclusive).
    pub ball_status: BallStatus,
    /// Foot the ball is on ("left" | "right").
    pub ball_foot: Option<String>,
    /// Ground keep share.
    pub ground_keep: f64,
    /// Teammates running depth and target.
    pub runs: BTreeMap<PlayerId, (i32, i32)>,
    /// Level share (ADR-062).
    pub level_share: f64,
    /// Public reception reckoning (no latents).
    pub reception: PublicReceptionReckoning,
}

/// Status of the ball in the scene (mutually exclusive).
#[derive(Debug, Clone, Copy, Serialize)]
pub enum BallStatus {
    /// Ball is in play.
    Live,
    /// Dead ball (restart).
    DeadBall,
    /// Penalty kick.
    Penalty,
    /// Throw-in.
    ThrowIn,
}

/// Whether the actor has room to carry the ball.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct CarryRoom {
    /// Whether the actor has room to carry.
    pub can_carry: bool,
}

impl PublicPerceivedScene {
    /// Build from the full `PerceivedScene`, keeping only public fields.
    #[must_use]
    pub fn from_full(scene: &ds_orchestrator::read::PerceivedScene) -> Self {
        let mut teammates = scene.teammates.clone();
        teammates.sort();
        let mut opponents = scene.opponents.clone();
        opponents.sort();

        Self {
            actor_position: scene.positions.get(&scene.actor).copied().unwrap_or((0, 0)),
            positions: scene.positions.clone(),
            goal: scene.goal,
            own_goal: scene.own_goal,
            ball: (0, 0, 0), // filled by caller
            teammates,
            opponents,
            keeper: scene.keeper,
            carry_room: CarryRoom {
                can_carry: scene.can_carry,
            },
            ball_status: match (scene.dead_ball, scene.penalty_kick, scene.throw_in) {
                (true, _, _) => BallStatus::DeadBall,
                (_, true, _) => BallStatus::Penalty,
                (_, _, true) => BallStatus::ThrowIn,
                (_, _, false) => BallStatus::Live,
            },
            ball_foot: scene.ball_foot.map(|s| match s {
                ds_orchestrator::Side::Left => "left".to_string(),
                ds_orchestrator::Side::Right => "right".to_string(),
            }),
            ground_keep: scene.ground_keep,
            runs: scene.runs.clone(),
            level_share: scene.level_share,
            reception: PublicReceptionReckoning::from_full(&scene.reception),
        }
    }
}

/// Public reception reckoning: only geometric / perceived fields.
#[derive(Debug, Clone, Serialize)]
pub struct PublicReceptionReckoning {
    /// Reading of the game (actor's own, public to him).
    pub reading: f64,
    /// Control radius in cm (public constant from reception.json).
    pub control_radius_cm: f64,
    /// Teammates' first touch as perceived.
    pub first_touch: BTreeMap<PlayerId, f64>,
    /// Heights of players in scene (public).
    pub heights: BTreeMap<PlayerId, f64>,
    /// Intesa with teammates (match data, public to actor).
    pub intesa: BTreeMap<PlayerId, f64>,
    /// Aerial force as perceived.
    pub aerial: BTreeMap<PlayerId, f64>,
    /// Believed reaches (cm) — geometric, derived from public reactivity.
    pub ball_reach: BTreeMap<PlayerId, f64>,
    /// Pass miss by mate — EXCLUDED if derived from latents.
    /// Included here as geometric projection only; actual values may be
    /// substituted with a public placeholder if they expose latents.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub pass_miss_by_mate: BTreeMap<PlayerId, f64>,
}

impl PublicReceptionReckoning {
    /// Build from the full `ReceptionReckoning`, keeping only public fields.
    #[must_use]
    pub fn from_full(r: &ds_orchestrator::read::ReceptionReckoning) -> Self {
        Self {
            reading: r.reading,
            control_radius_cm: r.control_radius_cm,
            first_touch: r.first_touch.clone(),
            heights: r.heights.clone(),
            intesa: r.intesa.clone(),
            aerial: r.aerial.clone(),
            ball_reach: r.ball_reach.clone(),
            pass_miss_by_mate: BTreeMap::new(), // excluded by default
        }
    }
}

/// One offered zone by the team (off-ball actor's `choose_offer_place`).
#[derive(Debug, Clone, Serialize)]
pub struct OfferedZone {
    /// Unique ID: `possession_seq`-`actor_slot`.
    pub offer_id: String,
    /// Center of the zone, cm.
    pub x_cm: i32,
    /// Center of the zone, cm.
    pub y_cm: i32,
    /// Radius of the zone, cm.
    pub radius_cm: i32,
    /// Role of the offering player.
    pub offered_by_role: String,
    /// The actor who made this offer.
    pub offered_by: PlayerId,
}

/// An option the engine puts in front of the carrier (Plane B).
#[derive(Debug, Clone, Serialize)]
pub struct OptionRecord {
    /// Stable ID within the possession.
    pub option_id: String,
    /// Kind of action.
    pub kind: String,
    /// Target player (for pass/loft/through).
    pub target: Option<PlayerId>,
    /// Geometric score (Plane B).
    pub geometric: f64,
    /// Visibility (0..1, read filter input).
    pub visibility: f64,
    /// Admission reason (public rules only).
    pub admission_reason: String,
    /// Linked `offer_id` if this option derives from an offered zone.
    pub offer_id: Option<String>,
    /// Whether it passed the read filter and was admitted.
    pub admitted: bool,
}

/// The chosen option.
#[derive(Debug, Clone, Serialize)]
pub struct ChoiceRecord {
    /// The `option_id` that was chosen.
    pub option_id: String,
    /// The kind of the chosen option.
    pub kind: String,
    /// Target if applicable.
    pub target: Option<PlayerId>,
}

/// Execution details for the chosen action.
#[derive(Debug, Clone, Serialize)]
pub struct ExecutionRecord {
    /// Kind of action executed.
    pub kind: String,
    /// Receiver (for pass).
    pub receiver: Option<PlayerId>,
    /// Outcome of the action.
    pub outcome: String,
    /// Distance of the pass/shot, cm.
    pub distance_cm: i32,
    /// Duration in ticks.
    pub duration_ticks: u32,
    /// Delivery type for aerial classification.
    pub delivery_type: String,
    /// Cross details (mutually exclusive with aerial long ball / clearance).
    pub cross: CrossRecord,
    /// Aerial duel details.
    pub aerial_duel: AerialDuelRecord,
}

/// Cross details.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct CrossRecord {
    /// True if this was a cross attempt.
    pub cross_attempted: bool,
    /// True if cross completed (received).
    pub cross_completed: bool,
}

/// Aerial duel details.
#[derive(Debug, Clone, Serialize)]
pub struct AerialDuelRecord {
    /// True if this was an aerial delivery.
    pub aerial_delivery: bool,
    /// True if an aerial duel was contested.
    pub duel_contested: bool,
    /// Side that generated the delivery ("home" | "away").
    pub delivery_side: Option<String>,
    /// True if the `delivery_side` won the aerial duel.
    pub duel_won_by_delivery_side: Option<bool>,
}

/// Decision record emitted at carrier decision time.
#[derive(Debug, Clone, Serialize)]
pub struct DecisionRecord {
    /// Stable ID derived from match/possession/tick/actor.
    pub decision_id: String,
    /// Match seed.
    pub seed: u64,
    /// Possession sequence number within the match.
    pub possession_seq: u64,
    /// Absolute tick when the decision was made.
    pub tick: u64,
    /// The actor who decided.
    pub actor: PlayerId,
    /// The team of the actor ("home" | "away").
    pub side: String,
    /// Public perceived scene.
    pub perception: PublicPerceivedScene,
    /// Zones offered by teammates this possession.
    pub offered_zones: Vec<OfferedZone>,
    /// Options generated and their admission from `ChoiceContext`.
    pub options: Vec<OptionRecord>,
    /// The chosen option.
    pub choice: ChoiceRecord,
    /// The `option_id` of the chosen option (from its Candidate).
    pub chosen_option_id: String,
}

/// Execution record emitted when the action is applied.
#[derive(Debug, Clone, Serialize)]
pub struct ExecutionRecordV2 {
    /// The `decision_id` this execution belongs to.
    pub decision_id: String,
    /// Stable ID for correlation of deferred actions.
    pub action_id: String,
    /// Match seed.
    pub seed: u64,
    /// Absolute tick when execution completed.
    pub tick: u64,
    /// The actor who executed.
    pub actor: PlayerId,
    /// Execution details.
    pub execution: ExecutionRecord,
}

/// Terminal outcome of a deferred action (launched -> resolved).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionOutcome {
    /// A pass was controlled by a team-mate.
    Received,
    /// A pass was controlled or cut out by an opponent.
    Intercepted,
    /// A pass was missed, stopped short, or lost.
    Missed,
    /// A shot crossed the goal line inside the goal mouth.
    Goal,
    /// A keeper saved, held or parried a shot.
    Saved,
    /// An outfield defender blocked a shot.
    Blocked,
    /// A shot hit the woodwork.
    Woodwork,
    /// A shot crossed outside the goal mouth or stopped short.
    ShotMissed,
    /// The ball left the field and a restart was awarded.
    OutOfPlay,
    /// An offside offence stopped play.
    Offside,
    /// A foul stopped play.
    Foul,
    /// A restart or whistle interrupted the deferred action.
    Interrupted,
    /// The action has no deferred resolution applicable.
    NotApplicable,
    /// An internal inconsistency prevented a normal resolution.
    Error,
}

/// Resolution record emitted when a deferred action terminates.
#[derive(Debug, Clone, Serialize)]
pub struct ResolvedRecord {
    /// The `action_id` of the launched action being resolved.
    pub action_id: String,
    /// Match seed.
    pub seed: u64,
    /// Possession sequence number at resolution time.
    pub possession_seq: u64,
    /// Absolute tick when the action was resolved.
    pub tick: u64,
    /// Explicit terminal outcome.
    pub outcome: ResolutionOutcome,
}

/// A hash digest for regression testing (internal, not exported to JSONL).
#[derive(Debug, Clone, Serialize)]
pub struct TraceDigest {
    /// Public state hash (Blake3 of geometry + choices + public events).
    pub public_state_hash: String,
    /// Event chain digest (Blake3 of serialized ADR-116 events).
    pub event_digest: String,
    /// 24 match metrics.
    pub metrics: BTreeMap<String, f64>,
}

/// Trait for trace sinks. Called at decision time without altering simulation.
pub trait TraceSink: Send + Sync {
    /// Called when the carrier decides.
    fn on_decision(&mut self, record: DecisionRecord);

    /// Called when the action is executed (may be same tick or later).
    fn on_execution(&mut self, record: ExecutionRecordV2);

    /// Called when a deferred action reaches its terminal outcome.
    fn on_resolved(&mut self, record: ResolvedRecord);

    /// Called at match end for final digest.
    fn on_match_end(&mut self, digest: TraceDigest);
}

/// No-op sink (trace disabled).
pub struct NoTraceSink;

impl TraceSink for NoTraceSink {
    fn on_decision(&mut self, _: DecisionRecord) {}
    fn on_execution(&mut self, _: ExecutionRecordV2) {}
    fn on_resolved(&mut self, _: ResolvedRecord) {}
    fn on_match_end(&mut self, _: TraceDigest) {}
}

impl Default for NoTraceSink {
    fn default() -> Self {
        Self
    }
}

/// Blake3 hashing helper for determinism.
///
/// # Panics
/// Panics if `serde_json` serialization of an event fails (should not happen
/// for `Serialize` types without custom serializers that fail).
#[must_use]
pub fn hash_public_state(
    positions: &BTreeMap<PlayerId, (i32, i32)>,
    ball: (i32, i32, i32),
    events: &[ds_stats::MatchEvent],
) -> String {
    let mut hasher = blake3::Hasher::new();
    for (pid, pos) in positions {
        hasher.update(&pid.slot().to_le_bytes());
        hasher.update(&pos.0.to_le_bytes());
        hasher.update(&pos.1.to_le_bytes());
    }
    hasher.update(&ball.0.to_le_bytes());
    hasher.update(&ball.1.to_le_bytes());
    hasher.update(&ball.2.to_le_bytes());
    for e in events {
        // Serialize deterministically
        let s = serde_json::to_string(e).unwrap();
        hasher.update(s.as_bytes());
    }
    hex::encode(hasher.finalize().as_bytes())
}

/// Generate a deterministic `decision_id` from stable fields.
#[must_use]
pub fn decision_id(seed: u64, possession_seq: u64, tick: u64, actor: PlayerId) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    possession_seq.hash(&mut h);
    tick.hash(&mut h);
    actor.slot().hash(&mut h);
    format!("{:016x}", h.finish())
}

#[cfg(test)]
mod tests {
    use super::ResolutionOutcome;

    /// `Error` is reserved for an internal inconsistency and is never emitted
    /// by the engine; the invariant test (`tests/cases/trace_diagnostics.rs`)
    /// enforces that absence on real matches. Its wire name is pinned here so
    /// a schema change is deliberate, and it is distinct from every normal
    /// outcome, so no resolution can be mistaken for it.
    #[test]
    fn the_error_outcome_is_a_reserved_wire_value() {
        let error = serde_json::to_string(&ResolutionOutcome::Error).expect("json");
        assert_eq!(error, "\"error\"");
        for outcome in [
            ResolutionOutcome::Received,
            ResolutionOutcome::Intercepted,
            ResolutionOutcome::Missed,
            ResolutionOutcome::Goal,
            ResolutionOutcome::Saved,
            ResolutionOutcome::Blocked,
            ResolutionOutcome::Woodwork,
            ResolutionOutcome::ShotMissed,
            ResolutionOutcome::OutOfPlay,
            ResolutionOutcome::Offside,
            ResolutionOutcome::Foul,
            ResolutionOutcome::Interrupted,
            ResolutionOutcome::NotApplicable,
        ] {
            assert_ne!(
                serde_json::to_string(&outcome).expect("json"),
                error,
                "a normal outcome must not share the reserved wire value"
            );
        }
    }
}
