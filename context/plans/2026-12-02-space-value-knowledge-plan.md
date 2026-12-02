# Plan: what a zone is worth, as each player knows it (A, then B)

The design: `2026-12-02-space-value-knowledge-design.md` (approved 2026-12-02). Carried out as orders of the chain (`context/prompts/OPENCODE-CHAIN.md`); Claude Code reviews and merges each.

## Today's code

- `ds-calculator/src/thought.rs::ThoughtBalance::space_value(distance_to_goal_cm, length_cm, chance)` = `1 + near + chance / possession_value`, `near = 1 − distance / length` (unsourced).
- The actor's wrapper `ds-orchestrator/src/read.rs::space_value(p, goal, other)`; the loss is the same call with the goals swapped (`actor.rs:249`), so a zone measured from the `goal` argument mirrors itself.
- Callers: `actor.rs`, `behaviour.rs:81`, `offball.rs` (286, 614, 759, 764), and from the engine `ds-match/src/plugins/duels.rs:303-305`, `ds-match/src/state.rs:634`.
- `thought.json`: `possession_value` 0.02.
- Probes: `tools/ds-reference/probes/wyscout_possession_value.py` (real, has a goal-after column), `tools/ds-reference/examples/possession_value_probe.rs` (engine; its goal column and its minute are wrong).

## A — the common base

**Order 001 — the two tables, read-only.** Fix the engine probe: a goal belongs to a possession when the side's Goal event falls after the act and before the other side's next on-ball act (today it can count a later possession's goal); the minute must be the match minute, not the half's (add 45 in the second half, as the event's half field says). Run the real probe (380 matches) and the engine probe (seeds 42..101). Report both "goal after" and "shot after" tables by (tenth, flank/inside), side by side. No SIM.

**Order 002 — the source, no behaviour.** A new `L0-match/balance/zone_worth.json`: the real "goal after" table by (tenth of the length from the own goal, flank/inside), flank = the outer fifth on either side as in the probe; `_source` naming the probe, the dataset and the date; a `SOURCES.md` entry. A loader `ds-calculator::thought::ZoneWorth` (embedded, parsed once like `ThoughtBalance`), `fn worth(&self, along_cm, across_cm, length_cm, width_cm) -> f64`, its `embedded_zone_worth_is_valid` test and a test that the table rises from the own goal to the opponents'. Nothing reads it yet. No SIM.

**Order 003 — the value of a space reads the table (behaviour, SIM bump).** `space_value` becomes `1 + max(chance, worth(zone)) / possession_value`; `near` goes; the wrapper in `read.rs` computes the zone from `p` and the goals (the side attacking `goal`). Every player reads the table fully (sharpness comes in 004). ADR-052 §3 amended in its ADR file (a line: the near term replaced by the zone's worth, the design's path). Twin: the same free mate twenty metres forward or back of the passer in the middle third, the forward pass worth more than today's by the table — written first, red on `origin/main`. Then: SIM bump, CHANGELOG, `regen` of goldens and seeds, the ds-match suite, C2, the measure `ds-reference compare --reference <flat bundle> --seeds 42..101` and `choice_zone_probe`. Report: covered metrics against SIM 262 (21/24 at 262), passes, the forward shares by zone against real, the engine's goal-after table against real.

**Order 003b — the unit from the source (the maintainer, 2026-12-02, after 003).** 003 kept 21/24 but the forward share fell (own third inside 32% -> 27%): the real table divided by the declared `possession_value` (0.02) rises less than the old `near` in the own half. `possession_value` becomes measured, with its definition fixed before measuring: the share of a side's possessions that end in its goal (Wyscout Serie A 2017-18), written as measured (A5-bis), still SIM 263; then the same measure as 003.

**Order 004 — sharpness by game reading (behaviour, SIM bump).** `K'(z) = r·K(z) + (1−r)·mean(K)`, `r` the actor's game reading on the same 0..1 reading the thought already makes of characteristics (find it; no new range). Only the actor reads his own (ADR-112): the engine-side callers in `duels.rs`/`state.rs` keep the plain table, say so in the report. Twin: two readers, the poorer sees the zones flatter. SIM bump and the same checks and measure as 003.

## B — the actor's own knowledge (orders written after A is merged)

005 the record of possessions per player in a match (plane B, a fact); 006 the season store of `n(z)`, `g(z)`, `w` per player in an L1 crate; 007 the match takes each player's knowledge; 008 the debut-age source and `w`. Each gets its own order with the same form when A is on `main`.
