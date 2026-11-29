# ADR-108 — A mate is known as far as he is trusted (DD-50)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-50
- **Implements:** foundations §3, "every actor has his three planes"; VISION §3
- **Depends on:** ADR-052 (every player thinks), ADR-058 (the reception read by the passer), ADR-094 / SIM 179 (the mate's believed stride from understanding and reading), OI-102 / SIM 149 (the believed aerial value)

## Decision

The passer evaluating a mate (his first touch, his worth in the air) no longer reads the mate's truth: he reads what he believes about him. The belief is the truth to the extent he trusts what he has seen, the rest an average man:

    believed = 0.5 + trust × (true − 0.5),   trust = intesa × game_reading

It is the same trust with which since SIM 179 he believes the stride of a mate attacking depth, and the same average man (0.5) with whom he sees every opponent. No new number: the centre of the scale, the pair's understanding (already in the match state) and his `game_reading`.

With LUNA: the finger is the mate's first touch and aerial play; LUNA is that everyone knows the others only through what they have seen of them. A well-drilled pair and a good reader know each other as they are; a stranger, or someone who reads the game badly, sees an average man. Real match: the playmaker who knows his striker's feet gives him a difficult ball; the newcomer receives an easy one.

## Consequences

- SIM_VERSION 188 → 190 (189 remains with the abandoned branch `sim-189-first-time`). Golden regenerated; pair and extra-time seeds move to 49 (draw, penalties) and 42 (decided at 90').
- `ReceptionReckoning.intesa`, filled by `ds-match` alongside `run_pace`; `ds_orchestrator::actor::believed_of_mate`.
- Twin `a_mate_is_known_as_far_as_he_is_trusted`.
- Measure 42..101: 6 out of 22, as the remeasured 188; no metric changes band.

## Rejected

- Leaving the truth: an oracle in the passer's reading, against the three planes of every actor.
- An understanding threshold (like `intesa >= 0.5` of the prediction): a jump without a cause; graded trust is already in the engine.
