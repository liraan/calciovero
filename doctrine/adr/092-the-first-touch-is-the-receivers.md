# ADR-092 — The first touch belongs to the receiver (DD-33)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-33
- **Closes:** OI-123 (ADR-053 §5, "The ball won at full speed and run past is the reception, open")
- **Amends:** ADR-058 §5 (body side and orientation "Declared, not read yet")
- **Depends on:** ADR-035 (no dice), ADR-048 §4 (declared numbers),
  ADR-083 (the ball stays physical whatever the label), ADR-088/089 (the
  carrier's braking)

## Context

The maintainer, watching seed 42 in 2.5D: "can't you fix these behaviours yourself? they are clearly things that don't happen in the real match … watch the match tick by tick, then the most important thing is to understand why it happens, not the specific fact". The case indicated is the "red 9" at second 16 (home slot 8, GUI label `slot + 1`).

Tick by tick: at tick 152 he controls the ball at 2 cm with velocity −67 cm/tick; at tick 153 the first touch sends the ball at 4,84 cm/tick in direction `(0.7775, 0.6289)`, back towards whoever passed it, with `period = 0` and `held_cm = 0`; from tick 154 to 188 the man has the ball as his target (`overdue`) and brakes according to SIM 173/174, but inertia carries him 651 cm past the ball at tick 170, while the ball moves about 70 cm; at tick 189 he is back at 0 cm and plays it long (tick 190, `z = 127`). 37 ticks, 3,7 s.

The cause is architectural, not the individual case: in `SpatialState::follow_carrier`, branch `won`, the first touch takes `dir` and `speed` only from `won` (the velocity with which the ball arrived) and from `spill_of`. The receiver's velocity, which `move_agents` has already updated in the same tick, is not read. The player's direction only enters at the **next** touch, via `carry_target` and `agent.velocity`. The control is therefore an act of the ball, not of the man.

Filtering with LUNA: the finger is the incoming vector and the `first_touch` residue; LUNA is the same player arriving, with his own run and his own control ability, who chooses where to put the ball as soon as he takes it. What changes is how he executes, not who takes the ball, nor the control rule, nor the physics of the free ball.

## Decision

In the `won` branch, if the receiver runs against the pass (`run·ball < 0` and `pace >= 1`), the first touch uses **his** running direction, with `period_of(carrier, pace)`, `touch_speed(pace, period, keep)` and the incoming braking: the same formula as the next touch, the same declared numbers. In the other cases (ball stopped, receiver stopped, run in the same direction as the ball) the touch remains that of SIM 93: the ball has the velocity residue declared by `reception.json` and whoever takes it chases after it. No new threshold, no new `BallState`, no dice (ADR-035).

## Verification on the real match

Seed 42, SIM 176 → SIM 177: ticks with the carrier more than 90 cm from the ball drop from 8296 to 2864 (−65%), those with the ball stopped and the carrier far away from 7558 to 1766 (−77%); episodes from 609 to 513 and the peak from 839 to 675 cm, in 65.000 ticks instead of 63.200. On seed 53 passes stay at 1302 (1196 before the fix) and the two water breaks stay two.

Guards: `a_man_running_into_the_pass_takes_it_with_him` (twin: same incoming ball, only the receiver's running direction changes) and `a_ball_won_is_taken_where_it_is`, which stays green and blocks the stopped-receiver case of SIM 93. The audit of ball states confirms that `advance_ball` does not read `BallState`: the InFlight → Loose boundary happens after the physics and preserves the residual velocity (ADR-083).

## Rejected

- **Putting the ball under the foot at every reception:** tried, it halved passes on seed 53 (1196 → 630), goals (6 → 2) and made a water break disappear. It changed the act, not only the execution.
- **Changing `first_touch_keep_max_milli` or `touch_steps_max`:** they are declared data; the defect was who chose the direction, not how much residue remains.
- **Adding a gate on `BallState`:** labels do not command physics; the carrier's touch is a football act, not a change in the law of the ball.
- **Removing the SIM 173/174 braking:** it is already the correction for the carrier who overshoots his own ball; with the touch in the right direction inertia no longer carries him 651 cm past.

## Consequences

`SIM_VERSION` 177, golden and seeds regenerated (cup 58 → 49, draw at 90' 49 → 42, decisive 42 → 43). The guard `nobody_moves_faster_than_his_legs` now excludes the placement of the red card: it is a Law rule, not a run. The decisions of the Laws of the Game remain in `plugins/referee.rs` (DD-31).
