# ADR-070 — The orders in the choice

- **Status:** Accepted (delegated, 2026-11-17) — to be reviewed by the maintainer
- **Date:** 2026-11-17
- **Decision:** DD-12, from the maintainer's answer of 17 November ("Yes, now": the instructions in each player's choice, before the calibration)
- **Amends:** ADR-059 §3 and §4 (the quick instructions, the transitions and the tasks of the board)
- **Depends on:** ADR-049 (every choice is the player's), ADR-052 (the reading), ADR-059, ADR-068 (the channels)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

The maintainer changed the tactical settings and did not see the players change their attitude. He was right. The quick instructions ("more pressing", "everyone forward") and the transitions only moved the point of the block where a player stands when he holds his position (`shape.rs`). They did not enter his choice: whether to press, whether to set off, whether to come short. The individual task on the board (ADR-059 step 4) did enter the choice (`obey`), but was worth anything only if the requested act was already among his options at that moment. A striker behind the ball never has the option of attacking the depth, so the task "attack the depth" moved him by 1 cm: the test that measured it passed by chance, and at SIM 148 it stopped passing.

## LUNA

An instruction changes what the player wants to do, not where the engine puts him: whoever receives the order to press goes pressing, if his discipline accepts what he leaves behind to do it.

## Real match

- **How the actors recognise it:** after the order to press, the two nearest to the carrier go at him; the striker asked for depth waits on the last defender's shoulder; after losing the ball with counter-pressing the side does not run away backwards.
- **What it depends on:** the coach's order, arrived through its channel (ADR-068); the discipline of whoever receives it; the scene he sees.
- **Who produces it:** the player, with his choice (ADR-049); the coach only asks.

## Decision

1. **The team's orders are requests in each player's choice** (`SpatialState::team_asked`), like the board's tasks, and pass through the same discipline rule (`obey`, ADR-059 §4). The individual task comes first; if there is none, the team's order applies:
   - **off the ball**, with "more pressing", or in the seconds after losing the ball with counter-pressing: the two nearest to the carrier are asked to press (the same two the defender's thinking already considers, ADR-052 §5);
   - in the seconds after losing the ball with "back": everyone is asked to hold his position;
   - **on the ball**, in the seconds after winning it: the counter-attack asks to attack the depth, "keep the ball" asks to come short.

   The block shift of ADR-059 §3 stays as it was: it is where whoever holds his position stands.
2. **The place of whoever must attack the depth is on the last defender's shoulder.** With his side in possession, whoever has the task "attack the depth" holds his position on the line of the penultimate opponent (Law 11), shorter by the `offball.json` margin the run already respects, in his corridor. From there the run becomes one of his options.
3. **No new numbers:** the discipline rule, the two nearest and the offside margin are already there.
4. **Twins with a visible effect, not of one centimetre** (`tests/instructions.rs`), over six matches after the order and the same match up to the order:
   - with "more pressing" the nearest to the carrier is at least half a metre closer to him (8.5 m instead of 9.7);
   - with "attack the depth" the striker is at least two metres ahead of the ball (35.9 m instead of 31.3).

## Consequences

- Matches without instructions do not change: the three goldens and the tuning measure are the same with and without this ADR. `SIM_VERSION` 148 carries it together with the contacts at every small step (ADR-069).
- The basic tactical rules that every side has without instructions (the pressing triggers, covering and doubling up, compactness between the lines, chosen by the maintainer on 17 November) are the next step, with their own ADR, before tuning.

## Rejected alternatives

- **Stronger orders by moving the block more:** the player would remain a moved point, not one who chooses, and the shift numbers are arbitrary anyway up to L3.
- **The order always carried out:** it would take away the player's discipline (ADR-059 §4). The undisciplined player who does not press is a real match.

## Dated notes

- **2026-11-17 — the depth-run twin measures the line (`SIM_VERSION` 149).** The twin measured how far ahead of the ball the striker is, a measure that moves with where the ball goes too. At 149 the task still brings him 2.4 m closer to the penultimate opponent's line (3.9 m instead of 6.3), but only 1.2 m further ahead of the ball. Now the twin measures what the task asks for, the distance from the line, with at least one metre of difference (`a_striker_asked_to_run_waits_on_the_last_line`). **SIM 225 (ADR-118):** the twin now measures a midfielder (`a_midfielder_asked_to_run_waits_on_the_last_line`): the striker waits on the line even without an order, so the order can no longer move him by a metre.
