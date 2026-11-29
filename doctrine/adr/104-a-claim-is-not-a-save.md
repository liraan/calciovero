# ADR-104 — A keeper's claim is not a save (DD-46)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-46
- **Implements:** the internal contradiction of the SIM 186 measure (saves 20,80 > shots on target 17,45)
- **Depends on:** ADR-021 (the referee is not physical), ADR-039 (read/choose/contact/band), ADR-045 (the goalkeeper is an actor), ADR-052 (the value of a space), ADR-065 (the match record is a contract)

## Decision

In the match record, the keeper who claims a cross emits `Save` with `claim: true`: it is an action by the keeper on the box, not a save of a shot. `ds-reference` counts as **saves** only `Save` events that do not carry that flag. No event is changed, removed or renamed, and no number in `balance/` is touched.

With the two filters: the **finger** is the `Save` event, its `claim` flag, the tick and the `Shot` event that precedes it (or does not); **LUNA** is the same keeper who chooses to come out and take the ball rather than save it — his reading of the cross and his technique do not change. What changes only is what the record *says* about that act: not a save, a claim.

The reason is not the metric's band but an internal impossibility: every save follows a shot on target, so saves cannot exceed shots on target. At SIM 186 saves 20,80 exceed shots on target 17,45. On seed 42 the record has 21 `Save` events, of which 9 with `claim: true` and 11 shots on target: removing claims leaves 12 saves, consistent with the 11 shots.

## Consequences

- No SIM bump, no golden or seed regenerated: the engine does not change. What changes is the reading of the record in `tools/ds-reference/src/engine.rs`.
- The twin `a_keepers_claim_is_not_a_save` uses the same match (seed 42): only the `claim` flag changes. Without the distinction saves are 21; with it they are 12, and the difference is exactly the number of claims.
- The measure `ds-reference --seeds 42..101` is re-read without adapting numbers (A5-bis). The count of metrics in band may rise by one; it is not a tuning goal, it is the consequence of counting only saves.

## Rejected

- Changing the engine event from `Save` to `Claim`: it introduces a new type and changes the record contract (ADR-065) and the golden, with no gain in reading: the `claim` flag is already there.
- Touching the saves band: the band is real data, not a weight.
- Ignoring the contradiction because "saves follow shots anyway": it is the counting defect this decision removes.

## Dated notes

- **2026-11-22 — Status: accepted (delegated, DD-46).** No new number, no behaviour changed on the pitch: only the meaning of the count.
