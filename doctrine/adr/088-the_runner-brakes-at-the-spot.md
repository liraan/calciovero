# ADR-088 — Whoever runs to a restart stops on the ball (DD-28)

- **Status:** Accepted (delegated, 2026-11-20) — to be reviewed by the maintainer
- **Date:** 2026-11-20
- **Decision:** DD-28
- **Amends:** SIM 150 (`send(id, spot, true)`, SIM 150: do not teleport 22 men in one tick)
- **Depends on:** ADR-035 (no dice), ADR-052 (the scene read), ADR-069 (small steps, continuous body)

## Context

The maintainer in 2.5D (seed 42): "before controlling the ball he approaches and goes past it, then retraces his steps and controls it" — not a one-off, but something seen "continually in the match". *[translated]*
Filtering with LUNA, the gesture is not the one of DD-22/ADR-082: the ball is awaiting a restart, out of play, and whoever goes past it is the
**designated kicker** at every free kick, corner and kick-off.

`call_restart` sends the kicker to the spot with `send(taker, spot, true)`. The
`run` was introduced in SIM 150 to say "go at a run, but at your own pace, without
jumping 10-27 m in one tick as before". In `move_agents`, however, `run` became
`contests`, and whoever contests is given `top_s` by the engine without braking: the kicker
arrived at full speed (75-100 cm/tick, `movement.json`), overshot the spot
by as much as 6 m, turned and tried again until the referee (`within`) found him
close enough to restart. The stoppage lengthened and the gesture was visible at
every restart.

## LUNA

The finger: the kicker's position, the restart spot, the distance in
centimetres, the tick counter, the `send(id, spot, true)`.

LUNA: the same player, sent to take the restart, with the same
speed, the same acceleration and the same brake he has at every other instant
of the match. His identity does not change in front of the wall: only that his
body receives "run" without receiving "brake when you arrive". *[translated]* The agency is
in the execution of the gesture — how he arrives — not in which gesture he chooses. Tactics do not enter: no order from the bench says where to stop.

## Decision

1. **Whoever is sent to a spot brakes in order to arrive there.** In `move_agents`, when
   `sent` contains the player, the desired velocity is
   `top_s.min((2.0 * decel_s * (dist - arrive).max(0.0)).sqrt())`, with
   `arrive = BODY_RADIUS_CM` (45 cm, SIM 173): the same braking already used for
   whoever arrives at any point, but exhausted just **before**
   arrival, not on the point. "Run" remains the manner of going (not a
   teleport), not the permission to carry momentum into the kick.
2. **Whoever contests a live ball stays at full speed.** Braking applies
   only to `sent.is_some()`: pressing, challenges and runs after the ball do
   not change. No new numbers: the deceleration is the one already declared in
   `movement.json`.
3. **The puppet twin holds.** What changes is the execution, not the choice: at
   the same scene the player chooses the same act. The guard
   `a_man_sent_running_stops_at_his_place` in `spatial.rs` failed before (overshot
   the point at tick 14, having arrived at 11) and passes now.

## The 173 finishing

Seeing the 172 2.5D, the maintainer says "mooooolto better", but "it still happens
to a lesser extent": "it is as if they had too much momentum". *[translated]* The trace of
the kick-off of seed 42 shows it: the kicker enters the wait at 106 cm
with 34 cm/tick, slides to 15 cm past the point, comes back. The 172
braked towards d=0, but the referee releases at 90 cm (`reach = 2*BODY_RADIUS_CM`):
the brake was not finished when the foot was still moving. By anticipating the end
of the braking at one body radius (45 cm), at release the kicker is 41 cm from the
ball and does not pass it. Same LUNA filter: the finger is the distance from the ball
at release, LUNA is the same player arriving with his foot still.
No new numbers — 45 and 90 cm are the body radius and the referee's
reach already used by `resume_restart` and `all_arrived`.
Trying to brake exactly at 90 cm stopped the body at 96 cm, just
out of reach: the referee no longer released it and the match froze
(25.000 ticks). That is why the brake ends before the wait, not on the wait.

## Rejected

- **Putting him back on the spot with a jump:** that is the teleport SIM 150 removed
  (74 jumps of 10-27 m per match).
- **Lowering `top_s` for everyone:** it would slow every challenge, not only
  arrival at a restart.
- **Increasing the referee's tolerance:** it would lengthen the stoppage again and
  leave the gesture visible.

## Consequences

- `SIM_VERSION` 173 (172: first braking; 173: braking exhausted within the body
  radius), goldens regenerated (first cup seed with penalties, seed 44, clean shootout
  and reused by the events test), entry in `CHANGELOG-SIM.md`, P1 in
  `spatial.rs` updated; the off-by-one of the kick-off guard in
  `golden_scenes.rs` is also corrected (the delay is measured from the goal tick, not
  from the next one): the 172 masked it with the overshoot.
- The restart no longer lengthens and the kicker arrives with his foot still while
  the wall is being set. No merge into `main` without authorisation.
