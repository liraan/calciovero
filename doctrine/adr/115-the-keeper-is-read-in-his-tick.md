# ADR-115 — The keeper is read in his own tick (DD-95)

- **Status:** Accepted (delegated, 2026-11-27) — to be reviewed by the maintainer
- **Date:** 2026-11-27
- **Decision:** DD-95
- **Implements:** `context/plans/CODE-AUDIT.md` T10; `context/RULES.md` C3
- **Depends on:** ADR-035, ADR-051, ADR-062, ADR-069

## The problem

In `advance_ball` the ball advanced, the line crossing was judged (`check_shot_crossing`) and only afterwards did the bodies move (`move_bodies`). The keeper who saved was therefore the one from the previous tick: with LUNA, the finger is the ball passing the goal plane and LUNA is the man who reads that flight and chooses HOW to meet it; a body frozen at the previous tick is not the scene he read. It was T10 in `CODE-AUDIT.md`, known since 2026-11-16 and left open "with an ADR".

## Decision

`move_bodies` runs before `check_shot_crossing`, immediately after `spatial.advance_ball()`. The save uses the keeper's position in that same tick, as it already does for every other contact in the same small step (ADR-069). The order of the other phases is unchanged.

The guard `the_keeper_moves_before_the_shot_crosses` reads `state.rs`'s source and fails if the two steps are swapped: it is not a new rule, it is the ordering invariant. It is not a scene twin because no act is born or disappears: only the instant of the same tick at which an already-present body is read changes.

With LUNA: the keeper is not deprived of the choice to come out, stay or dive; we simply stop judging his choice with the body of an instant earlier.

## Consequences

- `SIM_VERSION` 222 → 223; base/instructed/cup L0 golden, L1 golden and fixtures regenerated; `CHANGELOG-SIM.md` 223 and measure `ds-reference 42..101` in `L0-CALIBRATION.md`.
- The measure stays at 15 out of 20 comparable in band: goals 5,28 → 5,02 (still out), saves 5,08 → 5,83, shots on target 9,85 → 10,23, throw-ins 22,75 → 20,57 (worse), aerial duels 8,22 → 8,10. It closes none of the five out-of-band rows: it is state correctness, not tuning (A5-bis).
- `resolve_save`, the reach in `save.json`, the geometry of the posts and the judgement of the `on_target` event do not change.

## Rejected

- **Tuning the keeper's reach to raise saves.** `save.json` declares the arbitrary parameters and defers tuning to L3; choosing them by looking at goals would violate A5-bis and the `saves` row is already in band (T11).
- **Moving all body updates before the ball's advance.** It would also change who can touch the ball in flight, outside T10: the minimum necessary is moving a single call.
- **A new save option.** The keeper already has every choice; the defect was in the instant at which he was read, not in what he could do.
