# ADR-093 — The faster man takes the ball with him (DD-34)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-34
- **Extends:** ADR-092 / SIM 177 (the first touch belongs to the receiver), OI-123
- **Depends on:** ADR-035 (no dice), ADR-048 §4 (declared numbers),
  ADR-058 §5 (body side and orientation), ADR-083 (the ball stays physical
  whatever the label), ADR-088/089 (the carrier's braking)

## Context

After SIM 177 the maintainer asks to solve the problems in the match "within the vision of the deciding player". Reconstructing the carrier gaps still present on seed 42 (carrier more than 90 cm from the ball he has just won) leaves four long episodes: in all of them the player wins a ball rolling away at a few cm/tick and runs away at 50-60 cm/tick, overtaking it by 3-5 m, braking and coming back. Example: tick 665, away slot 8 takes the ball at (4276, 3475) and runs at (22, 53) cm/tick while the ball stays almost still; at tick 684 he is 466 cm away, then comes back.

SIM 177 covered only the case where the receiver runs **against** the incoming ball (`run·ball < 0`). Here he runs in the same direction, but is much faster than the rolling residue: the SIM 93 touch sends the ball forward at `spill` cm/tick and the man still gets in front of it. The cause is the same as OI-123: the first touch read the ball's velocity, not the relation between that and his own run.

Filtering with LUNA: the finger is the ball's `spill` residue and the man's velocity, two facts the player sees both in his own cone; LUNA is the same player who, as soon as he takes the ball, chooses to carry it at his own pace instead of chasing it. What changes is *how* he executes the control, not who takes the ball, nor the control rule, nor the physics of the free ball.

## Decision

In the `won` branch of `SpatialState::follow_carrier`, the first touch takes the man's running direction when he runs against the pass (`run·ball < 0`, already SIM 177) **or** when he is faster than the rolling residue (`spill < pace`), with `pace >= 1.0` in both cases. The formula is the same as SIM 177 and the next touch: `period_of(carrier, pace)`, `touch_speed(pace, period, keep)` and the already declared braking. The comparison is between two velocities in cm/tick (`control_spill` and the norm of `agent.velocity`): no new unit, threshold or constant. In the other cases (man slower than the ball rolling in his direction, ball stopped, man stopped) the touch remains that of SIM 93. No gate on `BallState`, no dice (ADR-035), free physics unchanged (ADR-083).

## Verification on the real match

A/B comparison, same seeds and same inputs, with and without the extra condition:

| metric (seed 42) | SIM 177 | SIM 178 |
| --- | --- | --- |
| ticks with carrier beyond 90 cm | 2814 | 1398 |
| beyond 200 cm | 1180 | 160 |
| beyond 500 cm | 257 | 0 |
| peak of the gap | 675 cm | 373 cm |
| passes | 1224 | 1255 |
| goals | 8 | 9 |

Seed 53: beyond 90 cm 2390 → 1456, beyond 200 cm 879 → 152, beyond 500 cm 213 → 0, peak 723 → 352 cm; passes 1212 → 1205, goals 10 → 3. The three long episodes of seed 42 disappear; one episode remains, due to a heavy touch from a standstill and not to the man overtaking the ball, outside the perimeter of this decision.

Guards: `a_man_faster_than_the_spilled_ball_takes_it_with_him` (twin: same incoming ball, only the man's running velocity changes) and, green, `a_man_running_into_the_pass_takes_it_with_him` and `a_ball_won_is_taken_where_it_is`, which block the SIM 177 cases and the SIM 93 stopped receiver.

## Rejected

- **Generalising to "no forward touch if the man runs against it":** the drastic version tried for SIM 177 (putting the ball under the foot) halved passes and goals and made a water break disappear; here only the relation between two already-read velocities changes, not the act of control.
- **Changing `first_touch_keep_max_milli` or `touch_steps_max`:** they are declared data; the defect is who chooses the direction, not how much residue remains.
- **Adding a gate on `BallState` or reading the true position of an unseen man:** labels do not command physics and the decision uses only what the carrier sees of himself and of the ball.

## Consequences

`SIM_VERSION` 178, golden and seeds regenerated (cup 49 → 48, draw at 90' 42 → 48, decisive 43 → 42, shoot-out of shots only 49 → 48). The decisions of the Laws of the Game remain in `plugins/referee.rs` (DD-31).
