# ADR-089 — The carrier also brakes when his touch runs out (DD-29)

- **Status:** Accepted (delegated, 2026-11-20) — to be reviewed by the maintainer
- **Date:** 2026-11-20
- **Decision:** DD-29
- **Amends:** ADR-088 (DD-28, SIM 172/173: braking was only for `sent`)
- **Depends on:** ADR-035 (no dice), ADR-051 (the scene read), ADR-069 (small steps), ADR-082/DD-22 (loose ball)

## Context

The maintainer authorised the 12'30" fix and asked for the comparison on the
real match. Filtering with LUNA, the act is not a restart: in open play the
carrier has played the ball forward, his `Touch` has expired and
he rereads the scene with the ball as target. AIR-088/DD-28 had taught braking to whoever is sent
to a point (`sent`), but `move_agents` still gave
`top_s` to whoever contests: the carrier chased his own ball at full
speed, got to within 9 cm at t=7490, overshot it by 255 cm and came
back. The same gesture as the kick-off, in another act of the match.

## LUNA

The finger: the expired `Touch`, the target returning to the ball, the distance in
centimetres, the tick counter, the velocity `top_s`.

LUNA: the same player, with the same speed, the same brake and the
same reading of the scene; only that his touch has ended and he rereads
where the ball is now. He is not taught a new gesture and he is not
told who must take the ball: what is taken away is the permission to carry
momentum past the point he chose. Agency stays in the execution, not in
which act he chooses; tactics do not enter.

## Decision

1. **ADR-088's braking also applies to the carrier returning to his own
   ball.** In `move_agents`, the `contests` branch already uses
   `top_s.min((2.0 * decel_s * (dist - BODY_RADIUS_CM).max(0.0)).sqrt())` for
   `sent.is_some()`; now it also applies when `overdue && Some(id) == carrier`.
   No new numbers: 45 cm is the body radius, the deceleration is the one
   declared in `movement.json`.
2. **The other challenges do not change.** Pressing, challenge and runs after a
   live ball stay at `top_s`: braking is only for whoever arrives at
   the ball he has just played.
3. **The puppet twin holds.** At the same scene the player chooses the
   same act; only how he arrives changes. The guard
   `the_carrier_brakes_when_his_touch_runs_out` failed before (122 cm of
   overshoot at tick 18) and now passes, together with
   `a_man_sent_running_stops_at_his_place`.

## Verification on the real match

Comparing seed 42's real matches before and after: tick 7470 is no longer
the same state (the fix also acts on antecedents), so the comparison is
act by act, not matching positions. In the new 12'28"-12'30" carrier
110 arrives at the ball with the distance falling to 5 cm and stays within the
arrival radius, without the 255 cm back-and-forth. The SIM 174 goldens are
regenerated; seed 65 is the first draw at 90', seed 111 the first shoot-out whose kicks are all shots (seed 77, used by the golden, has a `Pass` by the goalkeeper
after a save: an act to keep an eye on, not corrected in this ADR).

## Rejected

- **Attaching the ball to the foot:** it makes the ball a part of the body,
  contradicts ADR-053 and moves control outside the player.
- **Lowering `top_s` for all carriers:** it would also slow whoever is merely
  occupying his own space; the defect is in the arrival, not the speed.
- **Tweaking the possession statistic:** decisions-009 — the report is not the
  target, the logic of the act is corrected.

## Consequences

- `SIM_VERSION` 174, goldens regenerated, entry in `CHANGELOG-SIM.md`, P1 in
  `spatial.rs`, test seeds of `extra_time` updated. No merge into `main`
  without authorisation.
- The `Pass` in seed 77's penalties stays outside the fix: it is a different act and
  would require another decision with its own `SIM_VERSION`.
