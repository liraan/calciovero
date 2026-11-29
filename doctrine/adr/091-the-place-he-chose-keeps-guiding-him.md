# ADR-091 — The place he chose keeps guiding the player without the ball (DD-32)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-32
- **Amends:** ADR-071 (§5, the place without the ball), ADR-030 (fatigue as a dimmer)
- **Depends on:** ADR-035 (no dice), ADR-052 (every player thinks),
  ADR-059 §4 (role discipline), ADR-089/090 (braking and the pace of the
  real match)

## Context

The maintainer, watching the real match seed 42 after SIM 175: "they keep losing the ball every so often and above all the strangest thing is the movement without the ball, the players without the ball move as if without any logic that should guide them on the theme of fatigue for example, instead of covering spaces they seem to just make swaying movements like automatons". Then he clarifies: "it's quite common, I see it almost always as off-ball behaviour".

Measured on the tick record of the real match, 61.800 ticks, before the fix:

- **The ball stuck is not a fault.** All 7 runs of 607 consecutive ticks with `carrier = None` end with a `Goal`: 607 ticks = 606 + 1, i.e. the declared 60,6 s of `goal_to_kick_off_s` at 10 ticks/s. The other long runs (49-65 ticks) end with `ThrowIn`, `Corner` or `FreeKick`: they are restarts, not a ball nobody picks up. The restart taker already arrives 41-45 cm from the spot, within the 90 cm of `at_ball`; the stoppage text is declared data and must not be changed. So there is no second bug to fix: there is a legal stoppage already measured in the real match.
- **The swaying is real.** Counting the changes of direction of players without the ball in open play, the worst-moving player makes 92 of them in 61.800 ticks, with 2-3 cm steps: he is not covering a space, he is recalculating and braking at every decision. The two goalkeepers make 135 and 131, but it is their job to follow the ball's angle at every instant.

Filtering with LUNA: the finger is the memoryless argmax of `choose_closed_place`, the `hold_at` discarded as soon as `carrier` is `None`, the 45 cm body radius and the brake on the exact spot; LUNA is the same player, who reads the scene with his own fatigue and his own legs. What changes is how he executes, the place he keeps and the space he can still cover: the football act does not change, nor the team, nor the winner of the ball. Tactics only gives the tendency (danger and timeliness); the choice remains his.

## Decision

1. **The place read holds even while the ball is in flight.** In
   `SpatialState::move_agents` the `hold_at` is no longer filtered by
   `self.carrier.is_some()`: before, during every pass in flight, the chosen
   place was thrown away and replaced by the team's geometry (`block_target`),
   so a defender who had chosen a space followed the ball and went back to his
   place as soon as a carrier reappeared. A change of possession still clears
   the places (`set_home_in_possession`).
2. **A reread near the place held is the same space.** `set_hold_at` does not
   replace the place if the new one is within `BODY_RADIUS_CM` (45 cm,
   declared). No new threshold: a body's width is already the measure the
   engine uses to separate two players and with which ADR-088/089 stop someone
   arriving at a restart.
3. **Fatigue enters the choice of space, not only speed.**
   `TeamView::choose_closed_place` receives the player's fatigue (declared
   in `[0, 1]`) and discounts the value of a space in proportion to the
   distance from the player, measured in block lines
   (`depth_out_of_possession_cm / 3`, already declared and already used for the
   candidates). At full fatigue a defender does not go looking for danger
   beyond his own line: he covers the space he can still reach. No new
   numbers, no dice.
4. **Whoever arrives stops within a body of the place.** The braking of a
   player not in a duel now ends at `BODY_RADIUS_CM` instead of continuing to
   the exact point: without this margin, separation pushed the player out and
   braking brought him back in, every tick. The goalkeeper is excluded: he
   must follow the ball's angle at every instant. Duels and `sent` at restarts
   already have their own braking (ADR-088/089), unchanged.

## Verification on the real match

Comparison of seed 42, SIM 175 → SIM 176: the changes of direction of the worst-moving player drop from 92 (61.800 ticks) to 60 (63.200 ticks, 2,3% more), -35%; the two goalkeepers go from 135 and 131 to 141 and 137, because their task is to follow the ball, not to hold a place. The guards are `fatigue_keeps_the_tired_man_in_the_space_he_can_reach` (twin: same scene, only fatigue changes) and `a_near_reread_keeps_the_place_he_holds` (a reread within a body does not move the place). The 175 library tests remain green, including `move_agents_moves_the_goalkeeper_toward_the_ball_segment`, which imposed the goalkeeper exception.

## Rejected

- **Changing `goal_to_kick_off_s` or restart timings:** they are the measured data of the real match; the ball stopped 60,6 s after a goal is correct behaviour, not a fault. No text needed changing.
- **Adding a new hysteresis threshold:** the project forbids invented numbers; the declared body radius is enough to give continuity.
- **Removing `block_target` entirely:** it is the starting geometry of the role when no place has been read yet (ADR-071 §1): it remains the fallback.
- **Letting the engine decide who takes the ball:** no choice was changed; the swaying was execution and memory of the place, not agency.

## Consequences

`SIM_VERSION` 176; golden and seeds of tests regenerated. The decisions of the Laws of the Game remain in `plugins/referee.rs` (DD-31), unchanged.
