# ADR-075 — The offside line is read with an error (OI-98)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-16, from OI-98
- **Depends on:** ADR-062 (he sees what he looked at), ADR-071

## Context

The offside line was read perfectly (OI-98): players knew exactly where the last defender was. The real thing is not like that: a player reads the line with an error that depends on his reading of the game, and offsides are born from there (1.13 against 4.3 per match).

## Decision

1. In the place with the ball (ADR-071 §2-3), the offside line the
   player uses not to overstep it is read with an error: up to ~2 m
   for the worst reader, zero for the best.
2. The real offside check (Law 11) uses the actual positions:
   the error is in perception, not in the law.
3. The threshold is a constant declared in `state.rs`.

## Consequences

- `SIM_VERSION` 158. Golden regenerated.
- The twin is to be added: two players identical except for reading of
  the game, the same offer in depth: the best stays onside, the
  worst is caught offside.
