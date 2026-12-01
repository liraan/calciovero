# ADR-101 — A pass is worth the choice the mate will have (DD-43)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-43
- **Implements:** OI-116 (A), chosen by the maintainer on 2026-11-16 and confirmed on 2026-11-22
- **Depends on:** ADR-035 (no dice), ADR-039 (read/choose/contact/band), ADR-040 (salience of the pass), ADR-050 (the carrier reads what an option brings), ADR-052 (every player thinks), ADR-064 (the receiver's first touch)

## Decision

A pass's worth is not only the space of the point where it arrives: it is also the best choice the receiver will have *at that point*, read with the same thought as the passer, one step further on. The passer places the mate at the arrival point in the scene he already sees, gives him the ball at his feet and reads his options; the pass is worth at least the best of those. No new weight, no additional multiplication, no choice imposed on the mate: all his options remain available and he chooses when he gets there.

With the two filters: the **finger** is the ball's arrival point, the seen positions of mates and opponents, the background line and the tick; **LUNA** is the same passer imagining one step of the mate's thought, and the mate who, having arrived there, chooses how to play. What changes is *what the passer reads* of the future, not the gesture's label, not the Law, not the ball's physics and not the receiver's freedom to choose.

## Consequences

- `worth` remains ADR-052's measure; `worth_of` weighs the same quantity when the gain is already known. The ground branch of `pass_candidates` reads `receiver_best_pass`, which recurses one level of `pass_candidates` from the receiver's position: thought remains limited to the next decision, like keeping the ball (ADR-052 §4). The lofted and through branches do not change in this decision.
- No new number in `balance/`. The twin `a_pass_to_a_man_with_a_free_pass_is_worth_more` has the same first step in both scenes: only the receiver's next option changes (free mate against marked mate). Before the change the two values are equal; after, the extra step distinguishes them.
- The measure `ds-reference 42..101` is re-read without adapting numbers: the count of metrics in band is an effect of the model's shape, not a tuning goal (A5-bis).

## Rejected

- Valuing the pass with the receiver's five dribbles (the trial above SIM 134): it rewards forward space, not wide space; width almost unchanged and clearances, own goals, offsides and corners out of band. Removed.
- A new number for the receiver's "time on the ball": it would need a source and would be a weight, not a reading (option B of OI-116).
- Following more than one step in a row: thought is no longer limited and cost grows without a measure to justify it.

## Dated notes

- **2026-11-22 — Status: accepted (delegated, DD-43).** The maintainer chose (A) on 2026-11-16 and confirmed "oi-116 (a) ok proceed" on 2026-11-22. Implemented with SIM 186.
- **2026-12-01 — Amendment (delegated, DD-133, SIM 259): the lofted ball the mate controls is worth his next pass too.** The maintainer's order of 2026-12-01 (the four uncovered metrics as effects, their causes through what enters the decision, with LUNA and partita vera) found, in a trace of 43.816 decisions, that the same mate was worth more served on the ground than in the air: in his own third a sure long ball to a free mate was worth its landing's bare space (1,27), the short pass played instead its receiver's next pass (1,52). The moon is the same, the mate with the ball where it arrives; the finger, ground or air, changed how much of his future the passer read. Now a lofted ball he controls where it comes down (not contested, sure above nothing) is worth the best of its landing and the mate's next pass, read as for the ground pass. A contested ball stays worth its landing: the mate who wins it in the air does not have it at his feet, and his header or knock-down is not the next pass `receiver_best_pass` imagines (guard `a_long_ball_does_not_read_past_the_landing`, kept). The objection that removed SIM 210's lookahead (SIM 213: the ball can leave the pitch, and `lofted_missed_at` only saw his own goal) is answered first by DD-132 (SIM 258): a missed long ball that runs out is the restart the Laws give the opponents, where it is played. The §Consequences line "The lofted and through branches do not change in this decision" is superseded for the controlled loft; DD-76 is superseded with it. Twin `a_long_ball_he_controls_is_worth_his_next_pass`.
