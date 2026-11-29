# ADR-100 — The danger is the actor's own value (DD-42)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-42
- **Implements:** the "to be done separately" note of ADR-099 (D5)
- **Depends on:** ADR-035 (no dice), ADR-039 (read/choose/contact/band), ADR-043 (the actor decides), ADR-052 §5 (the value of spaces and the passing run), ADR-071 §5 (the off-ball scene belongs to the orchestrator), ADR-099 §4 (the orchestrator owns the state of the read)

## Decision

The value of the three dangers a defender weighs — the carrier's space, that of the man he would mark, that of the man he watches — is calculated by the orchestrator, in the same crate that then chooses the act. The engine only supplies the facts of the scene (`ThreatFacts`: where the man is, where he sees the others, the size of the pitch, the ground's friction). No value arrives already calculated from the engine, and no rule is duplicated: the points of coverage and of lane, the man to mark and the nearest marker remain in the engine, which passes them as facts.

With the two filters: the **finger** is the position of the carrier, of the man to mark and of the mates, the pitch dimensions, the tick; **LUNA** is the same defender who reads those positions and weighs how much each space is worth to him, before choosing how to close it. What changes is who owns the value, not the act's label, not the Law, not the physics of the pass.

## Consequences

- `TeamView::threats` and `TeamView::reaches` leave `ds-match/src/state.rs`; `offball::threats` and `offball::reaches` replace them in `ds-orchestrator`, with the same arithmetic. The twin `a_man_no_pass_can_reach_is_less_of_a_danger` (OI-117 (A), SIM 134) moves with the rule; the new twin `the_danger_is_the_actors_own_reading` shows that the value depends on what the actor sees and is deterministic.
- No new number in `balance/`, no formula changed, no new behaviour: golden and seeds stay identical. The SIM bump is due to the change of boundary between crates, not to tuning.
- The scene still passes true positions, as before: making the value depend on perception is a later step, with its own measure and its own SIM bump, not part of this decision.

## Rejected

- Calculating the dangers in `ds-match` and passing already-made `Threats` to the orchestrator: it would leave the actor's value in the engine's hands, which is exactly the defect ADR-099 §4 closes for latency.
- Duplicating `step_towards`, `marker` and `man_to_mark` in the orchestrator: they would be two rules for the same points (RULES A5); the engine calculates them once and passes them as facts.
