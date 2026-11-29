# ADR-094 — The through pass is a reading, not a geometry (DD-35)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-35
- **Extends:** ADR-047 (instinct is recognition), ADR-052 (every player thinks), ADR-050 (pass progress)
- **Depends on:** ADR-035 (no dice), ADR-043 (the actor decides), ADR-048 §4 (declared numbers), ADR-083 (`BallState` remains a label)

## Context

The maintainer, 2026-11-21: "go ahead and restore". The initial draft of this ADR asked to remove five constraints at once (the fixed rank in the chase for the loose ball, the exclusion of the carrier from marking, the withdrawal of `Press`, the 3×3 grid of the place, the discarded calculation of `brings()`). The authorisation given covers only the **modulation of the through pass** and the **restoration of the instinct** of `goes_for_loose_ball`: the other four constraints remain suspended, not implemented and not declared resolved.

The defect was in the through pass. `through_candidates` (`ds-orchestrator/src/read.rs`) moved the meeting point forward by a **generic** step of the running man, taken from `ThoughtBalance::believed_speed_cm_per_tick`. Two pairs with different understanding, two carriers with different readings and two mates with different strides sent the ball to exactly the same point: geometry was deciding for them.

Filtering with LUNA: the **finger** is the run the carrier sees and the velocity he reads from that run, within the cone; **LUNA** is the same carrier deciding how much to trust that reading — with the understanding he has with his mate and with his own `game_reading` — and choosing where to send the ball. What changes is *how* he executes the pass, not who takes the ball, not the physics of the ball (ADR-083) and not the mate's right to run.

## Decision

1. In `thought.rs`, for every mate who is running and whom the carrier sees,
   `scene.run_pace` receives the **seen** stride (`scene.motion`, i.e. the norm
   of `agent.velocity` via `dmath::hypot`), weighted between the generic stride
   already declared and the seen one:

   `believed = (intesa * game_reading).mul_add(seen_pace - generic_pace, generic_pace)`

   `intesa` is the existing pair memory, `game_reading` the carrier's latent
   already read for the through pass. With zero understanding or reading we
   stay at the old generic stride: no new behaviour for a pair that does not
   know each other. No new number, no dice (ADR-035), no new latent
   (ADR-047 §4): understanding and reading are the form in which the carrier
   recognises the mate's run.

2. In `read.rs`, `through_candidates` uses the individual mate's `scene.run_pace`
   (default: the generic stride, minimum 1 cm/tick) instead of the generic
   stride. The meeting point is still calculated by the same formula, with the
   ball's flight time and the lead already limited to 2000 cm: only how fast
   the carrier believes that mate runs changes.

3. `offball.rs` `goes_for_loose_ball`: rank 0 returns to being instinct (`true`
   at any distance), as before the draft. The chase for the loose ball is not
   a reward for the nearest player by rule, it is the recognition of the player
   who sees that ball (ADR-052, ADR-084); the gate `seen.contains(id)` remains,
   no omniscient reading of another's target.

## Verification on the real match

A/B comparison, same seeds, same inputs, SIM 178 against SIM 179:

| seed 42 | SIM 178 | SIM 179 |
| --- | --- | --- |
| passes | 1255 | 1195 |
| through balls | 20 | 22 |
| completed passes | 1130 | 1087 |
| goals | 9 | 5 |
| carrier beyond 90 / 200 / 500 cm | 1398 / 160 / 0 | 1460 / 225 / 0 |
| peak of the gap | 373 cm | 370 cm |

| seed 53 | SIM 178 | SIM 179 |
| --- | --- | --- |
| passes | 1205 | 1251 |
| through balls | 20 | 24 |
| completed passes | 1113 | 1140 |
| goals | 3 | 18 |
| carrier beyond 90 / 200 / 500 cm | 1456 / 152 / 0 | 1393 / 173 / 0 |
| peak of the gap | 352 cm | 377 cm |

Through balls increase on both seeds A/B and, over the 12 seeds 42-53, rise in 5 cases, stay the same in 3 and drop in 4: the rest is legitimate chaotic divergence of a deterministic simulation (a different stride changes the antecedents of everything that follows). The goal jump of seed 53 and the 1141 cm episode of seed 46 (34 ticks beyond 500 cm, ticks 38857-38891, initially a receiver running away from the first touch) are **unresolved**: they fall under the first-touch case already open in OI-123 and not under this decision. No statistic was used to choose a number: the only factors are understanding, reading and stride already seen.

Twin guard: `the_pace_he_believes_of_the_runner_moves_the_through_ball`
— same run, only the carrier's understanding/reading and the mate's stride change; the pass point changes. Also green are
`a_man_sent_running_stops_at_his_place` and `no_restart_stops_the_match`, which
block restarts: the first model, which used the mate's latent velocity, threw
the ball too long and made the ball die for 1213 ticks on seed 50 against the
threshold of 1212; reading the **seen** stride brings the guard back to green
without touching the threshold.

## Rejected

- **Using `hidden.top_speed_now` as the mate's stride:** it is an omniscient reading of another's latent and makes the restart guard fail; the carrier can only trust the stride he sees.
- **Cancelling the generic stride:** pair memory and reading are a weight on perception, not a replacement: whoever does not know the mate stays at the declared stride, does not guess.
- **Implementing the other four constraints of the draft:** not authorised in DD-35; they remain open as separate choices, with their own real match and their own SIM.

## Consequences

`SIM_VERSION` 179, golden and seeds regenerated (cup 48 → 64, draw at 90' 44 → 49, decisive 42 → 50, shoot-out of shots only 86 → 64). The celebration after the goal remains out: it is not a correction of a reading, it is a decision node that does not exist and is addressed with SIM 180. The decisions of the Laws of the Game remain in `plugins/referee.rs` (DD-31).
