# ADR-067 — The starting state of each player

- **Status:** Accepted (delegated, 2026-11-16) — to be reviewed by the maintainer
- **Date:** 2026-11-16
- **Decision:** DD-9, from decision AB (`context/plans/DECISIONS-2026-11-15.md`; `context/plans/L1.md`, "Training", point 7) *[translated]*
- **Depends on:** ADR-030 (fatigue), ADR-060 (states, not characteristics)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

Decision AB wants the match to receive each player's starting state as input: physical and cognitive freshness, condition, damage. This is an input to the engine, not a change to the football, to be put in L0 with its own test. L1's training will write these states; the match reads them. Today the engine reads only the starting fatigue. `condition` exists in the model but nobody reads it.

## LUNA

A match does not start from zero: everyone arrives with the body and the head of that week.

## Real match

- **How the actors recognise it:** the player coming back from an injury who fades after an hour; the one who played three days earlier and has no burst; the one who arrives from a long trip and gets the simple choices wrong.
- **What it depends on:** training, matches close together, travel, rest; all before kick-off.
- **Who produces it:** the week (L1); the match receives it.

## Decision

Every state is read by a consumer the engine already has. No new numbers.

1. **Physical freshness** is the complement of the starting fatigue (`PhysicalStateMinimal.fatigue`), as before.
2. **Cognitive freshness** is the complement of `cognitive_fatigue`. Starting mental fatigue adds to the physical one, up to 1, in slowing the decision. This is the form the engine already uses from concentration (Smith et al. 2016: mental fatigue slows decision-making).
3. **Condition** weights endurance: in the fatigue plugin its `endurance` counts for the share of its `condition`. Out of condition, he tires sooner.
4. **Muscle damage** (`damage`) is a fatigue the match does not pay back. The player starts at least that tired, and neither rest on the pitch nor half-time brings him below the damage.
5. **The base values** (fresh, in condition, no damage) leave the match as it was: the goldens stay identical. The plugins' contract has `condition`.

## Consequences

- L1 writes these states with training and travel; on the pre-match card the manager sees them.
- `match_sharpness` (match rhythm) stays without a consumer: L1 will decide whether it is a state distinct from condition or the same thing. Noted, not used.
- The form of cognitive freshness (the sum with the physical one) is a choice: it will be verified against the sources on mental fatigue in football when L1 writes it.
