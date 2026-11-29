# ADR-124 — A dead ball is kicked, not carried (DD-104)

- **Status:** Accepted (delegated, 2026-11-28) — to be reviewed by the maintainer
- **Date:** 2026-11-28
- **Decision:** DD-104
- **Depends on:** Laws 8, 13-17, ADR-080, ADR-119, ADR-052, ADR-062
- **Amends:** ADR-080 §Decision and ADR-119 §Decision (the restart taker's first act of the other restarts)

## The problem

T17 of the audit closed the throw-in (SIM 226 / ADR-119) and the indirect free kick (SIM 229 / ADR-122), but left the first act of the other restarts open. `restart_pass` tells the engine the ball is dead and `OffBallScene` (`dead_ball`, ADR-080) that nobody presses it; the taker's scene, however, did not know. `PerceivedScene` had only `penalty_kick` and `throw_in`. The taker of a goal kick, corner, direct free kick or kick-off therefore had the same options as a carrier with a live ball: `Advance`, `Carry`, `Hold` and `Shift`. With `hold = restart_pass.is_some()` the ball stayed under the body and followed the man (`spatial.rs`): the kick-off was carried, not kicked.

Temporary probe in `thought.rs` (removed, no engine file touched in the commit) on seeds 42..101: 1291 first non-kick actions, 21,5 per match; the kick-off was `Carry` in 60 matches out of 60, direct free kicks 50 `Advance` and 32 `Hold`, goal kicks 23 `Hold` and 19 `Advance`. The count was not at fault: it was a rule of the game the scene did not know.

## The filters

- **real match:** a restart begins with a kick or a throw; nobody can run with the ball stopped, shield it or stop it before the first touch. The kick-off, the corner and the direct free kick can instead go straight into the goal: Law 10 forbids only a goal from the first kick of an indirect free kick, already closed by ADR-122. Real rows of restart passes are not a rule and do not become an obligation to pass.
- **LUNA:** the finger is the ball held for the kick and the mate the taker sees; LUNA is the same taker who, with his qualities and his reading, chooses HOW to kick — to whom, into depth, into the box or as a clearance. What changes only is the fact that the ball is dead: legitimate choices are not removed, gestures the rule of the game does not allow are excluded.

## Decision

1. `PerceivedScene` has `dead_ball: bool`; `thought.rs` derives it from `restart_pass.is_some()`, the same fact that already derives `penalty_kick` and `throw_in`. It is a perception, not an order: the taker sees the ball ready for the kick.
2. With `dead_ball`, `build_choice` does not offer `Advance`, `Carry`, `Hold` nor `Shift`. Passes, shots and clearances remain, with their usual saliences: the taker chooses among the options the Law leaves him.
3. If he sees no option, the fallback is no longer `Advance`: he kicks long towards the opposing field with the distance `clear_length_cm` already declared in `kick.json`. No new number, threshold, option or event (A5-bis).
4. The twin `a_restart_taker_does_not_run_with_the_ball` puts the same man in the same scene, with a mate arriving and a choice of support on the strong foot: with a live ball he has carrying, holding and `Shift`; with a dead ball only the kicks and the pass to the mate.

## Consequences

- `SIM_VERSION` 231, entry in `CHANGELOG-SIM.md`. The probe after the gate no longer finds carrying, holding or `Shift` on any restart of the 60 seeds.
- Base/instructed/cup L0 golden and L1 golden regenerated; seeds (cup, draw at 90′, first kick of the penalty series) recovered with the one-off scans and updated. Measure `ds-reference 42..101` in `L0-CALIBRATION.md` §231: 12 out of 20 in band, no value chosen by looking at the band.
- T17 remains open only on the frequency of passes in restarts: the gestures left are all legal and remain the player's choices; a rule obliging the pass would need its own source, not a band.
