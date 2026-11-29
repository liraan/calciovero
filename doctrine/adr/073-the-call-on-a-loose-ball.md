# ADR-073 — The call on a loose ball (layer 3, first piece)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-14, from layer 3 of `context/plans/BEHAVIOURS.md` (approved by the maintainer)
- **Depends on:** ADR-049 (every player chooses his own act), ADR-052 (the measure of the game), ADR-071 (the place without the ball)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

Without understanding between them, two team-mates go for the same ball, or both leave it (BEHAVIOURS.md, layer 3). Until now the engine decides for each man separately: the nearest to a loose ball always goes, the second only if he reads well and would arrive first. There is no coordination between team-mates: nobody calls, nobody leaves it.

## LUNA

A pair that knows each other well splits the task without speaking: whoever goes, goes; whoever covers, covers. Each one's place takes account of where the other will go.

## Decision

1. **Understanding is per pair**, not per role (decision BB): how well one predicts the other. Key `(actor, team-mate)`, in `[0, 1]`.
2. **The initial value is match data** (decision BB: it is born from facts, the academy, the seasons together). At L0 those facts do not exist: every pair of the same side starts from a base understanding (0.5), declared in `state.rs::new`. It grows with successful plays together (a controlled pass between the two): to be done, left to the next step of the layer.
3. **The call on a loose ball:** the nearest (rank 0) always goes. A team-mate of rank >= 1 who knows the one going well enough (understanding above the `offball.json:intesa_yield_milli` threshold, 0.5) leaves him the ball and holds his position (covers). Below the threshold, the second reader can still go, as before: two on the same ball, or both still, is what a pair that has just met does.
4. **No new numbers:** the threshold is in `offball.json`; understanding is an engine latent, not a custodian characteristic.

## Consequences

- `SIM_VERSION` 155. Golden regenerated.
- The twin test is in `ds-orchestrator/src/offball.rs` (`a_teammate_he_knows_yields_the_loose_ball`).
- The growth of understanding from successful plays stays open (layer 3, next step), together with complementary movements and real calls ("leave it!", "I go!").
