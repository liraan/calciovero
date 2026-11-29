# ADR-117 — The air goes to the man who gets there (DD-97)

- **Status:** Accepted (decision of the maintainer, 2026-11-27)
- **Date:** 2026-11-27
- **Decision:** DD-97
- **Depends on:** ADR-042 §3, ADR-051, ADR-077, ADR-081 (choice C), ADR-040
- **Amends:** ADR-042 §3 for aerial contacts only

## The problem

`resolve_aerial` (`L0-match/crates/ds-orchestrator/src/lib.rs:700-719`) chooses the winner by taking the maximum of `aerial_force`: heading, explosive strength, maximum strength, height and the keeper's hands. Who arrives at the ball first and who is actually within its reach do not count. In the SIM 223 measure (`context/plans/L0-CALIBRATION.md:315`) aerial duels are 8,10 per match against 38,14 ± 12,98 in the real match; ADR-081 (C) has already given the second man to every high ball, but the outcome remains an abstract contest of forces.

This is not a distance to close by choosing a weight while looking at the band: that would be A5-bis. It is a model question: who meets the ball in the air.

## The filters

- **real match:** the finger is the tick's stride in which the ball passes at body height and the distance from the point; LUNA is the same man who arrives there and chooses HOW to contest. A report records the duel's outcome, not the force with which it was won.
- **LUNA:** the rule takes no option away from the player and fixes no desired outcome: it only says which bodies are in contact with the ball and in what order they meet it (ADR-051 §1-3, ADR-081 C). The choice remains in HOW to play that arrival.

## Decision

The outcome of an aerial duel is read in the following order, with no new numbers:

1. **Reach.** A man inside the catching radius always beats one who can only contest shoulder to shoulder (the distinction already present in `technique.rs::aerial_contenders`).
2. **Arrival.** At equal reach, whoever reaches the ball at the earliest step of the same tick wins. The step is already calculated from the ball's path, it is not a new threshold.
3. **Force.** If two men reach it at the same step, `aerial_force` decides as today; in a tie the first in the list remains (ADR-019).

This amends ADR-042 §3 only for aerial contact: contact still decides the outcome, but contact includes the order in which bodies reach the ball. No new parameter, state field, option or gesture: the football behind the ball does not become a "clear it" choice (DD-94).

## Consequences

- `resolve_aerial` reads arrival and reach together with force; its only caller in `technique.rs` passes the already available data (path step and distance from reach).
- A same-scene twin shows that whoever arrives first wins even if he is weaker in the air, and that at equal arrival force still decides.
- `SIM_VERSION` +1, golden and seeds regenerated, entry in `CHANGELOG-SIM.md`, measure `ds-reference 42..101` in `L0-CALIBRATION.md`. No number chosen by looking at the measure's result.

## Rejected

- **Keeping only `aerial_force`.** It is the current state: it ignores arrival and position, which ADR-051 and ADR-081 C ask to read.
- **Adding a weight for arrival/position tuned on the band.** A5-bis.
- **Rewriting the ground duel with the same rule.** Arrival order counts in the air; the ground duel already has its own geometry (ADR-042). Outside this decision.
