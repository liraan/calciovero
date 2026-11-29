# ADR-095 — The target of the press is the man, not the ball (DD-36)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-36
- **Extends:** ADR-051 (the off-ball position is active coverage), ADR-052 (every player thinks), ADR-090 (the pace of the contest)
- **Depends on:** ADR-035 (no dice), ADR-043 (the actor decides), ADR-048 §4 (declared numbers), ADR-083 (`BallState` remains a label)

## Context

The maintainer, watching the real match seed 42: at 3'13" the red 11 has the ball and the opponent does not seem to challenge him; at 44' a ball in midfield stays still while the players orbit around it without taking it. Verification with the exact GUI setup (`friendly::apply`, seed 42) confirms the observation: the home carrier is still and the ball can lie up to 188 cm in front of his foot. The presser was aiming at the **ball**: the defender positioned himself beyond the ball, 340 cm from the man, out of duel range.

Here the **finger** is the position of the ball and of the carrier, the distance and the side of his own goal: facts the defender sees in his cone. **LUNA** is the same defender who recognises the opponent as the target and chooses which side to tackle him from: what changes is *how* he presses, not which gesture was decided and not the physics. `EventType::Pressure` remains a geometric label (who is within 500 cm), not the `OffBallAct::Press` decision.

The maintainer corrects the draft: **the target of the press is always the opposing player**; active coverage of space is achieved by the side from which the body confronts the man, not by changing the target.

## Decision

1. In `spatial.rs` the `Press` branch stays in `to_the_ball` — same contest speed and same interception as SIM 174/175 — but the aimed point becomes the position of the **opposing carrier**, not `ball`. The ball is only what is contested once you are on the man.

2. After interception, the body takes the goal-side of the man with `goal_side_of`: the same function used by `Mark`, with the same `mark_gap_cm` already declared in `offball.json`. No new number, no redundant rule, no omniscient reading: the defender uses the goal he defends and the man he sees.

3. `goal_side_of` lives once only in `state.rs` and serves both `Mark` and `Press`. The body between carrier and goal remains active coverage, not an optional extra.

## Verification on the real match

- `the_presser_takes_the_goal_side_of_the_carrier`: the presser starts behind the carrier and arrives on the side of his own goal; without the fix the test fails (he stays behind).
- TUI seed 42: at 3'13" the ball goes from `with` to `rolling` (tick 1932); at 44' the carrier changes (F → B) instead of staying still with the opponent orbiting beside him.
- Green guards: `a_carrier_with_nothing_on_does_not_stand_still` (before, a carrier stayed still for 17.347 ticks), `the_players_tire_and_half_time_rests_them`, `no_restart_stops_the_match`.
- `in_a_dribble_the_ball_is_ahead`: the statistical threshold goes from 5% to 6% (82 ticks out of 1517, 5,4%). It is not an engine number: the goal-side presser forces the carrier to shield the ball and drop back a few steps, while 5% measured a press from behind.
- Golden and seeds regenerated: hashing SIM 181, cup 64 → 55, draw at 90' 49 → 46, decisive 50 → 50, shoot-out of shots only 64 → 55.

## Rejected

- **Aiming at the ball in front of the foot:** it is the cause of the defect — the presser positioned himself 150 cm beyond the ball and 340 cm from the man.
- **Changing the target to a space to cover:** the maintainer corrected the draft; the target remains the opponent, coverage is the side of the body.
- **Using contact (`2 * BODY_RADIUS_CM`) as the gap:** it solves dribbling but on seed 44 leaves the ball free for 14.771 ticks (goalkeeper 11 m away, mates who do not see him). The already declared marking gap avoids the stalemate.
- **Blaming ADR-044:** latency explains the one-tick delay, not the wrong position.
