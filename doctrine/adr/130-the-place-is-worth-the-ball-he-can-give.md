# ADR-130 — A place without the ball is worth the ball he can give from it (DD-131)

- **Status:** Accepted (delegated, 2026-12-01) — to be reviewed by the maintainer
- **Date:** 2026-12-01
- **Decision:** DD-131, option (b) of DD?-G (`context/plans/L0-CALIBRATION.md`, "The aerial duels" and "What a delivery offers next")
- **Depends on:** ADR-040 (salience of the pass), ADR-052 (every player thinks; §3 the value of a space), ADR-071 (the place without the ball), ADR-101 (a pass is worth the mate's next pass)

## Context

A man of the side with the ball chooses his place among his corridor and the two beside it (ADR-071), by what the place is worth to his side. That worth was the value of the space (ADR-052 §3: keeping the ball there and the chance of a shot from it), as free as he would be there, by the line from the carrier. A place on the flank gives almost no shot, so it was worth almost nothing, and the wide men left the flank for the inside corridors: the engine plays a quarter of the real share of passes to the flank from the second tenth of the width (12% against 24%), and an eighth of the real crosses. In real football the flank is worth what is delivered from it: a cross from the flank is followed by a shot about one time in nine, as often as a short pass inside the final third (Wyscout Serie A 2017-18, `probes/wyscout_deliveries.py`).

## Decision

A place is worth at least the best ball he could give from it: for each mate where that mate stands, the value of the mate's space, read with the same measure the place itself is read with from the carrier (the line from the place, how far a pass must go, the lines it plays past, as free as the mate is there). One step and no more, as a pass is worth the receiver's next pass (ADR-101). No new number, no weight, no choice imposed: the place is still chosen among the same places, with the same discipline to his zone (ADR-059 §4).

With the two filters: the **finger** is the place, the mates where they stand and the lines between; **LUNA** is the man who reads what he could do with the ball there, as the passer reads what his mate could do.

## Consequences

- `offball::offer_worth` is the one reading of a place; `choose_offer_place` weighs it. When the best ball from the place is worth less than the place's own space, the reading is unchanged to the bit.
- The value of a space (ADR-052 §3) stays a shot's: what changes is what the man without the ball reads, not the space's definition. The pass's lookahead (ADR-101) and the loft without lookahead (ADR-101 §Consequences) are unchanged.
- The delivery is read along the ground lane (`line_quality`), as the offered place is: a cross over the men in the lane is not yet credited here. Whether it should be is left to the measure, not chosen by it (A5-bis).
- Twin `a_place_on_the_flank_is_worth_the_ball_he_can_give_from_it`: the same flank place, carrier and opponents; only one mate, free in the box or deep in his own half. Before, the two were equal.
- SIM 257, measured on 42..101 and recorded in `L0-CALIBRATION.md` §257, read without moving a number.

## Rejected

- A grid of zone values from a source (an xT table): a value from outside the actor's scene, the same for every man and every moment; the thought would read a map instead of the pitch.
- Using the Wyscout shares as the delivery's value: a source checks the reading, it does not become it (A5-bis).
- Following more than one step: as ADR-101.
