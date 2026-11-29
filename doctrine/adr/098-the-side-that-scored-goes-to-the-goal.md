# ADR-098 — The side that scored goes to the goal (DD-40)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-40
- **Extends:** ADR-037 (DD-37: the celebration belongs to the team), ADR-094 (SIM 180 reserved for the celebration node)
- **Depends on:** ADR-035 (no dice), ADR-043 (the actor decides), ADR-048 §4 (declared numbers), ADR-065 §5 (the engine is not changed for the view), ADR-088 (men sent to a point, with braking), SIM 150 (no teleportation)

## Context

After SIM 181/182 the maintainer watches the GUI and reports: "the players don't go to celebrate" and "they are very disjointed tactically". Asked about the moment, he indicates the **stoppage after the goal**, not open play.

The observation is true on the exact GUI setup (`friendly::apply`, seed 42). DD-37 had given `Gesture::Celebrate` to all the men of the team that scored, but only as a pose and a jump: the frames recorded at tick 6137 show the centroids almost still. In the TUI, at minute 11 (tick 6600, after the goal at tick 6137), the team that scored has already spread out towards the positions of the kick-off: nobody approaches the scorer or the goal. As soon as the ball crosses the line, the engine sends everyone to their restarting places; the celebration is only an animation.

Here the **finger** is the `Goal` event, the tick, the goal-crossing point, the declared stoppage `goal_to_kick_off_s`, the positions and the `sent` destinations. **LUNA** is the same team that scored: it reads the goal and chooses to reach the goal together, then to return to the block for the kick-off. What changes is *how* it performs during the stoppage, not the event label, not the physics and not the kick-off rule.

The fix cannot live in the view (ADR-065 §5): moving bodies only in the image would invent positions that do not exist in the match record. Movement is football, so it belongs in the engine, with a SIM bump. The SIM 180 reservation of ADR-094 is thus closed.

## Decision

1. After a goal, `call_restart` receives `GoalParty { side_home, point }` from the real crossing point (`ball.rs`). The team that scored is sent running towards that point with the same `spatial.send` already used for restarts (SIM 150): no teleportation, no invented point. The team that conceded goes to its kick-off places exactly as before.

2. The goalkeeper of the team that scored stays at his goal and the kick-off taker (of the conceding team) goes to the ball: no man has to cross the pitch and come back.

3. The celebration lasts half of the stoppage already declared by `goal_to_kick_off_s`: at that tick `resume_restart` sends the team that scored back into its own block with the same `block_target` and the same on-foot progression used for the kick-off. The second half of the stoppage serves to return; the kick-off remains subordinate to Law 8, not to a new timer.

4. No new number, no dice, no behavioural latent: the only division is in half of a time already declared in the balance and already read by the view for the DD-37 pose. SIM_VERSION 183.

## Verification on the real match

- P1 `the_side_that_scores_goes_to_the_goal_before_the_kick_off` (twin: the scoring team is away, the other goes to its places): when the stoppage starts, the eleven of the team that scored have the goal point as destination; before half the stoppage the celebration is still underway; after, nobody has that point as destination any more. The goalkeepers do not set off.
- TUI seed 42, goal at tick 1384 (away in goal at `x = 0, y = 3657 cm`): the average distance of the eight away outfield men from the point drops from 35,1 m (tick 1390) to 6,4 m (tick 1480) and stays there until the end of the celebration; at tick 1720 they are already at 16,9 m and at tick 1785 at 61,9 m, heading for the kick-off places. Symmetry verified on the home goal at tick 14426 (`x = 10500 cm`): 35,0 m → 2,5 m, then the return. The restart after the goal happens at tick 2007, 623 ticks after the goal (606 declared plus 17 for Law 8): no extra dead ball.
- Golden and seeds regenerated: hashing SIM 183, cup 81 → 117, draw at 90' 53 → 44, decisive 42 → 42, shoot-out of shots only 81 → 117.
- `ds-reference compare --seeds 42..51`: goals 11.90 → 11.30, shots 49.30 → 47.60, on target 23.70 → 21.50, passes 1374.70 → 1384.00. The change is the expected effect of the different restarting positions, not a tuning.

## Rejected

- **Moving bodies only in the view:** ADR-065 §5 — the match record would say one thing and the screen another.
- **Sending everyone to the scorer:** the scorer is an event label and his body can be far from the crossing point; the goal point is an observed fact and serves everyone.
- **Celebrating for the whole stoppage:** it would remove the time to return and shift the kick-off, which must remain when everyone is in their own half.
- **A new number in `balance` (`party_s`):** the stoppage is already there and the view already uses it; a second number would give a second rule for the same fact.
- **Making the goalkeepers run too:** they would have to cross the pitch and return before the whistle, with no gain for reading the scene.
