# ADR-074 — Complementary movements (layer 3, second piece)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-15, from layer 3 of `context/plans/BEHAVIOURS.md`
- **Depends on:** ADR-049, ADR-052, ADR-071, ADR-073

## Context

A pair that knows each other well makes complementary movements: if my team-mate comes short, I go long, because I know he will do it (BEHAVIOURS.md, layer 3). Until now the place without the ball (ADR-071) took account only of where team-mates are now, not of where they will go.

## Decision

1. The place with the ball (ADR-071 §2-3) also weighs where team-mates are
   going: their velocity, a few ticks ahead, enters the crowding check,
   but only for those who know the team-mates well enough (understanding >= 0.5).
2. A pair that has just met ignores the forecast: only current
   positions, as before.
3. No new numbers: the forecast horizon (5 ticks) is a constant
   declared in `state.rs`.

## Consequences

- `SIM_VERSION` 156. Golden regenerated.
- The twin test is to be added in `state.rs::marking_tests` (two men
  of the same side, same zone, same velocity towards the flank: with
  high understanding they do not end up in the same corridor).
