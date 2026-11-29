# ADR-096 — The keeper changes the shot's worth, not the sight of the goal (DD-38)

- **Status:** Accepted (delegated, 2026-11-21) — to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-38
- **Extends:** ADR-046 (the actor chooses the post), ADR-047 (perception without omniscience), ADR-052 (the shot is a choice)
- **Depends on:** ADR-035 (no dice), ADR-043 (the actor decides), ADR-048 §4 (declared numbers), ADR-094 (nothing overrides the reading)

## Context

After SIM 181 the maintainer watches the GUI and reports: "instead of shooting at goal they pass to their mates". Verification on the exact GUI setup (`friendly::apply`, seed 42) finds two concrete situations: tick 32760, slot 10 at 314 cm from the goal, and tick 60021, slot 105 at 761 cm. In both cases the carrier passes.

A temporary probe on the decision (removed) reads why: slot 10 at (9999, 4336) has a shot with `geometric = 15.526` and `visibility = 0.083`, while the passes have visibility 0.333..1.0; slot 5 at (9729, 3069) has a valid shot with `geometric = 28.855` and `visibility = 0.705`, but the shot towards the covered post has visibility 0.000. The reading filter throws away the shot precisely when the keeper is on the shooting line.

The cause is `keeper_visibility`: a ramp on the distance from the keeper to the shot-post segment that zeroed the visibility of the covered shot. But the keeper's coverage is **already** in the shot's value (`chance`, then `geometric`, ADR-046): the same physical fact was counted twice, once as value and once as perception. The result is a reading error, not a reading of the game: the player no longer sees the goal because a man is in front of it.

Here the **finger** is the goal's opening from where one stands, the post lines, the keeper's position, the tick. **LUNA** is the same attacker who recognises that the goal is there and chooses how much each post is worth: what changes is *how* he reads the scene, not the decided gesture, not the physics and not the event label. A pass remains a pass even when it is a bad one.

## Decision

1. In `shot_candidates` the visibility of every shot is `goal_cone(pos, goal)`, the same geometric opening already used for the other readings. No ramp on the keeper in the perception filter.

2. The helper `keeper_visibility` is deleted, not kept with a floor: no redundant rule, no new number, no dice (ADR-035).

3. The keeper stays in the scene and keeps changing the **value** of shots through `chance`/`geometric`: reading the game belongs to the keeper, sight of the goal belongs to the shooter.

## Verification on the real match

- Twin `the_keeper_changes_the_shots_worth_not_his_sight_of_the_goal`: same shooter in the box, only the keeper moves from the covered post to the other side. The visibility of every shot stays equal to the goal cone; the value of the best shot changes. It is the invariant the old ramp violated: with the keeper on the line, visibility collapsed to 0.000.
- The old test `the_keeper_hides_the_shot_he_covers_and_only_that_shot` asserted exactly the confusion removed and was taken out; the test module is renamed `shot_perception_tests`.
- `ds-reference compare --reference L0-match/reference/serie-a-2017-18.json
  --seeds 42..51`: goals 9.20 → 11.90, shots 35.80 → 49.30, shots on target
  15.90 → 23.70, passes 1361 → 1374.70 (the value 181 was the comparison
  baseline). Conversion stays of the same order (26% → 24% of shots on target
  become goals): more shots are the expected effect of the correct reading, not
  a new tuned pathology. The absolute values remain far from the reference and
  divergence between seeds is chaotic, as already declared for SIM 179.
- Golden and seeds regenerated: hashing SIM 182, cup 55 → 81, draw at 90' 46 → 53, decisive 50 → 42, shoot-out of shots only 55 → 81.

## Rejected

- **Keeping the ramp with a higher floor:** it would leave perception depending on coverage, i.e. the double counting that causes the defect.
- **Removing the keeper from the shot's value:** the keeper must affect how good the shot is (ADR-046), not whether the goal can be seen.
- **Adding a minimum-distance threshold before shooting:** a new number and a rule that does not explain why the shot was invisible.
