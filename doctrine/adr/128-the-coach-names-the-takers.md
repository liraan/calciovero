# ADR-128 — The coach names the takers

- **Status:** Accepted (delegated, 2026-11-30) — to be reviewed by the maintainer
- **Date:** 2026-11-30
- **Decision:** DD-127, from decision BM (`context/plans/L1-COACH-STUDY.md` §7 ring 6)
- **Depends on:** ADR-035 (no die), ADR-112 (the vault stays shut), ADR-114 (the coach's roots), ADR-127 (what the coach sees, `coach_reading`)

## Context

The engine picks a set-piece taker at the moment of the restart (`set_pieces.rs`, `restart_taker`): for a corner or a free kick, the best deliverer among the outfield men within `taker_radius_cm` of the ball; for a penalty, the best finisher; the shoot-out order is the best finishers in turn (`shootout_order`). The "best" is read from the true characteristics in the vault (`GroundTruth::set_piece_taker`, `kick::set_piece_quality`). In a real match nobody chooses at the moment: the coach names the penalty taker, the corner and free-kick takers before the match, from what he knows of his men, and the players go to the ball because they were told.

## LUNA

The finger is who stands over the ball. The moon is the coach who, in the week, chose who takes them, as well as he knows his men.

## Real match

- **How the actors recognise it:** the same man takes the penalties and the corners match after match; when he is off the pitch, the next one named takes them.
- **What it depends on:** the coach's knowledge of his men's kicking (his reading), the foot.
- **Who produces it:** the coach before the match, not the engine at the restart.

## Decision

1. **The squad carries its takers** (`Squad.takers`): the penalty order (the five he would send to a shoot-out, first the match's penalty taker), the corner taker and the free-kick taker. Set by the season (`ds-coach`) before the match; a squad without takers keeps today's reading at the restart.
2. **He names them from what he sees** (ADR-127): each man's set-piece quality (`set_piece_quality`, the same formula the engine uses) rounded by his `coach_reading`, read in the vault (ADR-112); between two he reads the same, the lower identity, as every choice of his. No die, no new number.
3. **In the match the named man takes it** if he is on the pitch; otherwise the next named for a penalty, and today's reading at the restart for the others. The shoot-out follows the named order, then today's reading for whoever is left.
4. **Open, the second half of ring 6:** the plan on the estimated opponent (his set pieces defended, his strengths read through the coach's scouting), with its own ADR.

## Twins (the puppet test)

- The same eleven, two coaches differing only in `coach_reading`: the sharp one names the truly best penalty taker; the poor one can name another he reads the same.
- The same corner with the named taker on the far side of the pitch and a better deliverer next to the ball: the named one goes.
- The named penalty taker sent off: the next named takes it.

## Consequences

- Set pieces stop depending on who happens to be near the ball; a coach who reads his men poorly wastes his set pieces, and that shows.
- The human coach names his takers in the GUI (the same field), as he names his eleven.
