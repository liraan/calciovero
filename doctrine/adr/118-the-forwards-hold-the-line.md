# ADR-118 — The forwards hold the line (DD-98)

- **Status:** Accepted (delegated, decision of the maintainer, 2026-11-27)
- **Date:** 2026-11-27
- **Decision:** DD-98
- **Depends on:** ADR-051, ADR-059 §4, ADR-070 §2, ADR-071, ADR-019, Rule 11, ADR-062
- **Amends:** ADR-070 §2 (the onside place of a forward is no longer only for a man given the "attack the depth" task)

## The problem

T23 of the audit (`context/plans/CODE-AUDIT.md:187`): `shape.rs::place` puts the strikers at `line + depth`, with `depth_in_possession_cm` = 45 m, thus usually beyond the penultimate opponent. ADR-070 §2 corrects that place, but only for whoever has the individual task `Task::Run`. The default board (4-4-2, `ds-model/src/squad.rs:349`) has `Task::Free` in every slot: the strikers of every team without instructions stay beyond the line and can only be served if the assistant's whistle finds them offside. The engine puts them in a position Rule 11 forbids.

This is not a distance to close by choosing a margin while looking at the band (A5-bis): the margin already exists (`offball.json`, `onside_margin_cm`) and the line is already read by the same helper used by ADR-070.

## The filters

- **real match:** the finger is the role on the board (the attacking line, `depth` 1000 in `shape.rs`) and the penultimate opponent (Rule 11); LUNA is the same attacker waiting on the line and then choosing HOW to play: offers, sets off, comes back. A real striker waits on the defender's shoulder, not 45 m beyond.
- **LUNA:** the rule fixes *where whoever waits stands*, not *what he does*: it takes away no offering, run or any option, and does not impose the pass's outcome. The choice remains in the HOW (ADR-049, ADR-051, ADR-070 §1). The gate is Rule 11, not a veto on the choice (ADR-062).

## Decision

With the ball, a man drawn on the strikers' line (`role.depth == 1000`, an already declared extreme of the board) holds the position on the penultimate opponent's line, short by the same `onside_margin_cm` that ADR-070 §2 and the depth run already use. It also applies to whoever has `Task::Run`: ADR-070's rule remains, but an order is no longer necessary for it to apply to strikers.

No new number, option, state or gesture. The arrival point of a chosen run remains that of `offball.rs` and `state.rs::act_target`, already on the same line; only the place of whoever waits without having chosen yet changes.

The line is read as today (`spatial.rs::second_last`, from bodies' positions). The perception defect reported by OI-98 / ADR-062 (c) — the line is read perfectly, without an error as a function of sight — remains an open question and is not resolved here: there is no source for the error, and inventing its magnitude to bring a band closer would be A5-bis. This decision adds no new hidden reading: it extends to the uninstructed the same reading that the instructed have used since SIM 148.

## Consequences

- `block_target` applies the correction to every striker in possession, without looking at the board's tasks; the `Task::Run` branch remains for men the board draws further back.
- A same-scene twin changes only the player's role (striker against midfielder) and shows that the striker waits on the line, the midfielder does not. No passing or running option is taken away.
- ADR-070's historical twin moves from a striker to a midfielder: with the striker already on the line by this rule, the "attack the depth" order can no longer produce the one-metre difference it measured. ADR-070 remains verified for whoever is drawn below the strikers' line.
- `SIM_VERSION` +1, golden and seeds regenerated, entry in `CHANGELOG-SIM.md`, measure `ds-reference 42..101` in `L0-CALIBRATION.md`. The number of offsides is a check, not a target: no value is chosen by looking at it.

## Rejected

- **Adding a gate on the pass towards men beyond the line.** It would be a clamp on the carrier's HOW (preferences-010): the choice remains his and offside is called by the referee (Rule 11).
- **Moving the offer back in `shape.rs` with a new margin or weight.** The margin is already there and no new number is justified by a source (A5-bis).
- **Moving the whole block back.** It imposes position on non-strikers and destroys the width and lanes read by ADR-052; the block's task remains in `shape.rs`.
- **Reading the line from perceived positions with a new threshold.** The eye's threshold (ADR-062 (b)) concerns the passer's whistle, not the waiting position; a new freshness or acuity remains without a producer (DD-77, A5-bis).
