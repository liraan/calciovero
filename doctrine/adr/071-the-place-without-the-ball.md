# ADR-071 — The place without the ball

- **Status:** Accepted (delegated, 2026-11-17) — to be reviewed by the maintainer; emended 2026-11-19 (puppet test, §Decision 5), amendment implemented as a separate cause in SIM 165 (2026-11-20)
- **Date:** 2026-11-17; amendment 2026-11-19
- **Decision:** DD-13, from decisions BK and BL (`context/plans/BEHAVIOURS.md`, layer 2, approved by the maintainer; his corrections of 17 November: cover and compactness are tendencies of the player, layer 2, in L0)
- **Amends:** the block of `shape.rs` (VISION §3, ADR-059 §3) as the way a man chooses his place: it stays as the start zone of his role
- **Depends on:** ADR-052 (every player thinks, §5: the acts without the ball chosen with the measure of the game), ADR-059 §4 (the discipline rule), ADR-062 (he sees what he looked at)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

The maintainer watched the match: "it looks more like Subbuteo than football". *[translated]* Whoever has the ball thinks with the measure of the game; the other twenty, when they hold their position, go to a point computed by `shape.rs`'s geometric formula, anchored to the ball. The measure tool (`ds-reference scene`, golden at SIM 151) shows it: the two most advanced stand 30 m ahead of the ball, still; 23% of completed passes go backwards against Serie A's 16%, and 22% forwards against 31%; with the ball, the ball is in its own half 79% of the time.

## LUNA

Without the ball a footballer occupies the space worth most to his side, starting from his role: not a point, a chosen space.

## Real match

- **How the actors recognise it:** the striker coming short between the lines when the ball is behind, the winger staying wide while the full-back comes inside, nobody in the same corridor as a team-mate, the centre-backs behind the ball.
- **What it depends on:** the space he sees (ADR-062), his role, his discipline and his reading.
- **Who produces it:** the player, with his choice (ADR-049); the coach's shape only gives the zone he starts from.

## Decision

1. **The shape stays, as the role's starting zone:** the point of `shape.rs` is his place in the coach's drawing (the board, decision AL). It is no longer where he stands: it is where he looks from.
2. **With the ball, the candidates** (SIM 152). The language of space of `BEHAVIOURS.md`:
   - **corridors:** the pitch in five corridors (the two flanks, the two half-spaces, the centre), the pitch width divided by five; the candidates are in his corridor and the two neighbouring ones;
   - **lines:** his place, and one line further forward and one further back; a line is a third of the depth of the block with the ball (`block.json`, three lines); never beyond the offside line, shorter by the `offball.json` margin.
3. **With the ball, the worth of a space** is the measure of the game (ADR-052), the one thinking already uses to offer himself, and the distance at which the carrier can play the ball to him (the plausible distance of ADR-040):
   - how much the space is worth to the side (`read::space_value`);
   - how free he would be there (`read::soon`, against the nearest opponent he sees);
   - how clean the passing line from the carrier is (`read::line_quality`).

   Two rules of occupation, from layer 2:
   - **never two team-mates in the same corridor and on the same line:** a space with a team-mate in his corridor, less than half a line away, is worth zero to him;
   - **preventive defence:** whoever has the place in the shape's defensive line stays behind the ball.
4. **The zone is the discipline.** Candidates do not leave his zone (his corridor and the two neighbours, one line forward or back): staying there is keeping the coach's drawing; inside the zone he chooses for himself the space worth most. Discipline still weighs where it weighed (ADR-059 §4): how much he holds his position against the other acts (offering, attacking the depth), and how much he follows the board's tasks. An early version also passed the space through the `obey` rule, with the zone as the request: the disciplined player almost never moved from the shape's point, and Subbuteo remained (measured: the two most advanced from 30.4 to 29.7 m ahead of the ball).
5. **Without the ball** (SIM 154): the spaces he closes, by the same reasoning, within the tendencies of covering and compactness (18 and 19: the second man covers the space if the first is beaten; whoever is far from the ball squeezes towards the centre and the goal) and of the side of the goal (20). The candidates are those of §2 — his corridor and the two neighbours, his line and one forward or back — with the line taken from the depth of the block without the ball. A space is worth what it is worth to the opponents (`read::space_value` towards our goal) and how soon one of them can be there (`read::soon`), the carrier excluded: his space is the pressing, another act. Whoever closes it is the team-mate nearest to that space: two zones do not overlap. The weight is on the goal side (20); covering behind whoever presses stays his own act (18, `Cover`).

   **Amendment 2026-11-19 — the puppet test.** The phrase "every space weighs zero and the coach's place remains" has fallen: it is the puppet. The order on the pitch must be an effect of the player's cognition, not a point imposed by the shape (the maintainer's objective, `context/plans/L0-CALIBRATION.md`). In the code of the time (`state.rs::choose_closed_place`) the value of every space is `danger * soon`: far from the ball `soon = 0` for everyone, so every space weighs zero and the player stays at the shape's geometric point — and changing his reading, his understanding or his ability changes nothing. The puppet test (change only the reading, the same act must change) fails here.

   The amended rule: when no opponent arrives soon in the zone, the space does not weigh zero — it weighs what the **player** reads in it with his cognition (the lesson of §3: `read::space_value`, `read::soon`, line quality, reading the team-mate), within the zone discipline assigns him. The shape stays where he looks from (§1), not where he ends up. No new numbers: the measure of the game already present is used. The implementation is a separate cause, with its own `SIM_VERSION`, golden, twin test (same anchor, only the reading changes: the chosen point must change) and measure over the 60 matches. Implemented in SIM 165: when no opponent arrives soon, the player's reading chooses the line in his corridor; the neighbouring corridors stay weighted by the game, so the winger does not abandon the flank. Twin `the_reader_leaves_the_given_place_the_blind_man_keeps_it`; the pressing test and the foot test are intact.
   **Note 2026-11-21 (DD-41) — the rule changes house, not content.** `choose_closed_place` and its scene (`ClosedPlaceScene`) move from `ds-match/src/state.rs` to `ds-orchestrator/src/offball.rs`, the actor's read (ADR-041, ADR-043, ADR-099 §4): it is the player who reads which spaces are worth something, so the evaluation lives with the reading, not with the application of the rules. No formula, weight or threshold changes: ADR-071 §5 stays the rule, the twin `the_reader_leaves_the_given_place_the_blind_man_keeps_it` stays the gate. The references `state.rs::choose_closed_place` above and in `BEHAVIOURS.md` are historical (where the rule was born in SIM 165).

6. **No new numbers:** the corridors are the pitch width divided by five; the line comes from the block's depth; the values from the measure that exists.

## Consequences

- `shape.rs` stays: it gives the starting zone. The board's instructions (ADR-070) still move the zone and add responsibility.
- The scene test comes from the measure tool. At SIM 152, on the golden: the two most advanced from 30.4 to 27.3 m ahead of the ball; the direction of passes does not change (23% forward, 23% backward, against 31% and 16% of Serie A 2017-18): the cause of backward passes is not the place of whoever holds his position, but the choice of whoever has the ball and whoever offers (the next step).
- At SIM 154, on the golden (the ten seeds 42-51, `ds-reference scene`): the block without the ball, the two widest from 39.2 to 40.0 m (real 37.0, Metrica matches 1 and 2), the two deepest behind the ball from 33.3 to 32.7 m; forward / lateral / backward passes 23/53/24 → 25/52/23 (real 31/53/16); the two most advanced ahead of the ball from 26.8 to 27.2 m; the rest still (jumps 0, the ball in its own half 74.4 → 74.7%). The carrier's knee does not change: his space is the pressing.
- The width of the block without the ball moves away from the real by 0.8 m (it was 2.2 m above the real 37.0, now 3.0): the choice does not touch the block's drawing, which stays the coach's and his numbers (`block.json`); its measure stays open for tuning.
- The layer 3 pairs (complementary movements, calls) build on top: the team-mate's forecast enters the space's worth.
- The SIM 154 measures listed above describe the behaviour **before** the 2026-11-19 amendment: the "rest still" and "ball in its own half at 74.7%" are the puppet the amendment wants to dissolve. They must be remeasured when the separate cause is implemented; the twin test that changes only the reading is the acceptance gate, not the table of distances.

## Rejected alternatives

- **A better geometric formula:** it would remain a computed point, not a choice; Subbuteo would change shape, not nature.
- **A dense grid of candidates:** football's language is made of corridors and lines, not metres; and the cost would grow without the player thinking better.
