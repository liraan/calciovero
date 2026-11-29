# ADR-111 — The body and the error: the real burst, braking, the long ball (DD-53)

- **Status:** Accepted (delegated, 2026-11-23) — to be reviewed by the maintainer
- **Date:** 2026-11-23
- **Decision:** DD-53
- **Implements:** phase 4 of `PITCH-AUDIT.md` (the body); ADR-052 (the player knows his own foot); Law 12
- **Depends on:** ADR-051, ADR-054, ADR-058, ADR-069, ADR-110

## The problem

Own goals were 1.95 per match against 0,10 in reality. Probes on the records (60 matches): more than half are 30-45 m balls played back to their own keeper under pressure, which arrive long and go over his head into the goal; the others are ground passes to the keeper that slip 1-2 m past him.

## Decision

1. **Interception counts velocity only towards the point.** `SpatialState::intercept` calculated where a man meets the ball with all his velocity, whatever direction he was running. A goalkeeper sliding along his line chose a far point on the trajectory, did not reach it, and the ball went past him. Now only the component of his velocity towards each point counts; someone running sideways or backwards starts from zero in that direction. Twin `a_man_running_away_meets_the_ball_no_sooner_than_one_standing`.
2. **The burst has the real profile.** `movement.json` gave a constant 2.5-5 m/s² up to maximum speed, read from Harper, Carling and Kiely 2019, but those are the thresholds with which GPS counts an acceleration in a match, not the capacity. Now: the acceleration-speed profile measured in real matches on professionals (Alonso-Callejo et al. 2022, *Scientific Reports* 12:19266, doi 10.1038/s41598-022-23790-w): A0 8.26-8.68 m/s² by role (DS 0.36-0.81), S0 9.22-9.50 m/s, acceleration decreasing linearly with speed. `accel_min` and `accel_max` = mean ± 2 DS (7.2 and 9.6 m/s²), from a standstill; when running, reduced by the share of his top speed already reached. The same profile in `run_in` (the interception). Maximum speed unchanged (7.5-10 m/s, consistent with S0).
3. **Running to a point means braking to arrive there.** In a duel the engine made men run at full speed up to the target, without braking. With the real burst the presser overtook the man and came back, 11 m each way (the test `the_presser_takes_the_goal_side_of_the_carrier` saw it). Now whoever goes to a point (the pressing man, the ball being met) brakes to arrive there, with his own deceleration, as whoever goes to take a set piece already does; whoever goes in for a tackle enters at speed.
4. **The passer knows his ball goes long.** The long ball carries the ball to `distance × (1 + error)` (`resolve_pass`). The passer now knows his own error like the shooter (ADR-052): his pass, his foot, his reading of the game, the pressure on the kick as the engine reads it (`kick_pressure`), his composure. If the long ball carries the ball beyond his own goal line between the posts, he sees the ball in his own net: that ball is worth nothing. For the ground ball the same rule on lateral deviation (`distance × error`) against the mate's reach plus the stretch he covers while the ball rolls: at these speeds nothing changes, it is kept for coherence.
5. **Law 12, clear chance in the box.** Since 2016 a clear scoring opportunity denied by a foul in the box, with a penalty awarded and an attempt to play the ball, is a yellow card, not a red. The engine always punished it with a red. Every engine foul is an intervention on the ball (tackle, pressing): in the box it is yellow. `FoulFacts.denial` (`Denial::No | Chance | ChanceForTheBall`); twin in the `card_for` test.

With LUNA: the finger is the velocity, the ball, the goal behind the keeper; LUNA is that a player knows his own body and his own foot, and does not play a ball he knows he cannot put where he wants. Real match: nobody plays a 40 m ball to his own keeper under pressure; whoever presses slows before the man; a professional's first step is explosive.

## Consequences

- `SIM_VERSION` 192 → 194 (193 is reserved for branch `sim-193-law7-stoppage`, not on main). Golden regenerated; cup and penalty seeds 90, extra time 44 (draw) and 42; the first injury of the `knock` test moves to seed 109 (range 42..121).
- `ReceptionReckoning.pass_miss_rad`, `control_radius_cm`, `ball_reach`; `read::own_pass_spread`; `actor::own_pass_miss`, `actor::believed_reaches`; `intercept` takes velocity as a vector.
- Measure 42..101 in `L0-CALIBRATION.md`: **4 out of 22** (main 192: 6). Own goals 1.95 → 1.05, offsides 13.4 → 9.98, aerial duels 7.6 → 16.6, goals 10.8 → 9.2, clearances in band. Fouls 27.5 → 35.2 and reds out of band (0.93, all fast slides from behind outside the box within 25 m: too many chances, not the Law); yellows 1.38 (the card only knows the fast slide from behind: the tactical foul that stops a promising move is missing, OI to open); passes 1838, shots 48.

## Rejected

- Keeping 2.5-5 m/s²: it is not a player's capacity, it is a counting threshold.
- Stopping at step 3 (6 out of 22, the best count): a presser oscillating 11 m around the man is wrong physics; A5-bis forbids choosing by looking at the metric.
- Touching the card thresholds (`reckless_speed_milli`, `excessive_speed_milli`) for yellows and reds: they are grade 3 and would be tuned by looking at the metric.
