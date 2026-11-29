# ADR-097 — The touch he never reached comes back under his foot (DD-39)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-39
- **Extends:** ADR-089 (the carrier brakes on his own ball), ADR-092 (the first touch belongs to the receiver), ADR-093 (the faster man takes the ball with him)
- **Depends on:** ADR-035 (no dice), ADR-043 (the actor decides), ADR-048 §4 (declared numbers), ADR-083 (`BallState` remains a label)

## Context

After the DD-38 fix, SIM 182 made the guard `a_carrier_with_nothing_on_does_not_stand_still` fail: on seed 42 a carrier stayed still for 979 ticks. The temporary probe (removed) describes the episode: ticks 50689..51668, home slot 9 at (9965, 3540), ball at (10122, 3588), 164 cm in front of the foot, `BallState::Possessed`, `ball_at_feet = false`, action read `Press`, score 1-3. The last touch was at tick 50575, from (9895, 2254), direction (0.167, 0.986), velocity 58.6 cm/tick, period 5.0 ticks, `held_cm = 0`: a ball played forward, not one held under the sole.

The touch stayed `due` but never `reached`: opposing bodies held the carrier still 164 cm from the point, while the ball had stopped out of reach. `thought.rs` returns before choosing when `!ball_at_feet()`, so no new decision was made; `follow_carrier` waited for a meeting that would never happen. A minute and a half of match on one man: it is the "very strange behaviour" reported in the GUI.

Here the **finger** is the ball stopped beyond reach, the touch period expired twice over, the man's body held back: facts of the scene. **LUNA** is the same carrier who, having failed to reach the touch he played, takes it back under his foot as he would with any ball he failed to take. What changes is *how* he executes the control, not the decision already made (`carry_target` stays the same) and not the ball's physics.

## Decision

In `follow_carrier`, when the touch has expired, has not been reached and at least two of its periods have passed (`period > 0`), the ball returns under the foot with the same `under_foot` used for every other unreached ball. No new number: the period is the one declared by the touch and the distance is the one already read between ball and foot. The two neighbouring branches remain intact: a dead ball taken where it arrives (`held_cm > 0`) and a poor touch rolling away continue to be controlled by their respective branches.

## Verification on the real match

- `an_unreached_touch_comes_back_under_his_foot`: the same touch played forward, the man held still by bodies; before the fix the ball stayed at 80+ cm (`(2501, 1550)`), after it comes back under the foot. The test also checks that recovery does not happen before the touch has had its time.
- The two first-touch guards, `a_ball_won_is_taken_where_it_is` and `a_man_running_into_the_pass_takes_it_with_him`, stay green: they are the ones that imposed the two-period window instead of "any expired touch".
- `a_carrier_with_nothing_on_does_not_stand_still` is green again: the 979 ticks of stillness on seed 42 disappear.
- TUI seed 42, frames 75/76/77: the ball passes from carrier H to C to E, without the minute-and-a-half stoppage. GUI frames recorded at tick 50689 without errors (visual checking of the images remains with the maintainer).
- Golden and seeds regenerated together with DD-38 (hashing SIM 182, cup 81, draw at 90' 53, decisive 42, shoot-out of shots only 81).

## Rejected

- **Waiting for physics to signal a stopped ball:** a dead ball under the foot has zero velocity just as one out of reach does: the condition triggered recovery on a touch just taken, breaking the two first-control guards.
- **Recovering at any touch expiry:** the same error, with the 80 cm distance shortened before its time.
- **Widening the carrier's reach:** it would change the duel geometry and a declared number, not just the recovery of his own ball.
