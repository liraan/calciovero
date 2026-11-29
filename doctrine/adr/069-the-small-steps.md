# ADR-069 — The small steps

- **Status:** Accepted (delegated, 2026-11-17) — to be reviewed by the maintainer
- **Date:** 2026-11-17
- **Decision:** DD-11, from decision BJ (`context/plans/DECISIONS-2026-11-15.md`); the unit approved by the maintainer on 17 November
- **Depends on:** ADR-048 §4 (the ball's physics as data), ADR-030 (movement), ADR-065 (the record)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

The engine thinks and moves 10 times a second. Decision BJ wants the movement of the bodies and the ball's physics to run at 50 steps a second in every match, while decisions stay at 10. It is needed because one day a human will drive a footballer with a pad, and the response must arrive in a few hundredths of a second. Without a human on the pitch, the small steps only move bodies and ball.

The engine worked in whole centimetres and whole velocities per tick. In a step of 0.02 s gravity is 0.4 cm and an acceleration goes from 0.1 to 0.24 cm/step: in whole centimetres they round to zero. The maintainer approved the proposal of a finer internal unit.

## LUNA

Football is continuous: a body accelerates and a ball falls at every instant, not in jumps of a tenth of a second.

## Real match

- **How the actors recognise it:** the ball bouncing at the right height, the defender arriving a step earlier, the ball going out or staying in by a hair.
- **What it depends on:** the fine time of the body and of the ball.
- **Who produces it:** the players and physics; the calculation step decides nothing.

## Decision

1. **Five small steps per tick** (`SUBSTEPS`): 50 a second with the match's 10 ticks a second. Decisions, perception, thinking, fatigue and the rules stay per tick.
2. **The internal unit is the hundredth of a centimetre** (`FINE`). The ball and every body keep their position and the velocity of the last step in this unit between one tick and the next. The rest of the engine, and the record (ADR-065, format unchanged), keeps reading centimetres and centimetres per tick, rounded.
3. **No new numbers:** every constant per step is derived from the one per tick.
   - **Velocities and accelerations:** velocities per step are one fifth of those per tick, accelerations one twenty-fifth. For gravity: 10 cm/tick² are exactly 40 hundredths per step².
   - **Friction:** the share the air and the grass leave per step is the fifth root of the one per tick, in millionths, computed once with `dmath`.
   - **Stop threshold:** 20 hundredths per step.
   - **Bounce:** restitution does not depend on the step. A bounce lower than one step of gravity is a roll.
4. **A body's target is chosen per tick, the body reaches it in steps.** Braking, the wanted velocity and the turn are recalculated at every step, from that step's position.
5. **The fine state restarts from centimetres** when someone has put the body or the ball elsewhere (a restart, a kick, a deflection, the separation of bodies).
6. **Whoever imagines the ball's flight** (`ball_at_line`) uses the same small steps: what is predicted is what happens.

## Consequences

- **The goldens are regenerated,** and stay the same on glibc and on musl: the arithmetic is integer or `dmath`.
- **The bounce from 2 m** now rises back inside the FIFA band for a good natural pitch (0.60-1.00 m). With the 0.1 s tick the step cut off part of the fall.
- **The cost:** about 3 seconds per match in release, with perception and thinking still at 10 a second.
- **The measure** (60 matches) is in `L0-CALIBRATION.md`: throw-ins rise from 16.8 to 25.9 (real 42.7), and corners and red cards get closer to the real values.
- **Not yet (at 147):** contact with the ball in the air (`meet_ball_in_air`) and reception were still checked once per tick. Done at 148: see the dated note.

## Dated notes

- **2026-11-17 — contacts at every small step (`SIM_VERSION` 148).** The ball's flight and each body's run keep where they are at the end of each of the tick's five steps. The aerial contact is judged at the first step in which the ball passes within someone's reach, with everyone where he was in that step. Reception is judged segment by segment of the ball's path, against where the man was at the end of the segment. With this, a rule of the same kind as "nobody receives his own pass": nobody meets in the air the ball he has just played, until someone else touches it. Without it, a headed ball was still at the head of the man who hit it at the next step, and he hit it again. No new numbers. Aerial duels do not change (6.1 against 38): OI-102 does not come from contact timing, it stays the second man on the high ball, for tuning.
- **2026-11-17 — the foresight in small steps (`SIM_VERSION` 149).** Where a high ball comes down (`drop_point`) and where a man meets a moving ball (`intercept`) are read in the same small steps the ball flies in. Before, they were read tick by tick, and where it came down was not quite where it was read to come down.
- **2026-11-17 — no faster than his legs, and round the man in his way (`SIM_VERSION` 150; the maintainer, 17 November: "going round whoever is in front of him is how he gets there, i.e. body movement, like walking"). *[translated]* A push of the separation of the bodies no longer moves a man faster than his top speed: pushed beyond it, he moves only as far as it lets him. A man whose straight way to where he goes crosses the body of another, before he gets there and unless it is the man he goes to, goes round him, two bodies' width to the side, by the side that makes his way shorter; on equal ways by his right (a fixed rule, declared, no die). How well he does it is his acceleration, his braking and his turn (`movement.json`), not a number of its own; the man standing does not move for him. Before, the separation pushed both back on the line between them, and a man walking to his half for a kick-off stood behind an opponent on the halfway line for the rest of the half (seed 47). Scene test: `a_man_goes_round_a_man_standing_on_his_way`.
