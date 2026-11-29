# ADR-077 — The second man on aerial balls (OI-102)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-18, from OI-102
- **Depends on:** ADR-049, ADR-051

## Context

On high balls only the nearest contested (rank 0): aerial duels were
10.4 per match against the real 38.1, because the second man never arrived.

## Decision

1. On every high ball, from both sides, the second man (rank 1)
   also reads the drop point and contests if he can reach it.
2. The nearest (rank 0) always goes; the second only if he can arrive. Reaching
   is not a fixed point: his `Target` carries the true rank,
   so the run with his own pace (`offball.rs::goes_for_loose_ball`,
   `ThoughtBalance::race`) and his reading of the game decide whether he goes.
   No new numbers.
3. Amended on 2026-11-20 by ADR-081 (choice C): before, the reading was
   limited to the defending side and to the pass in flight, and the aerial
   `Target` hardcoded `rank: 0`, so the second man's run never started.

## Consequences

- `SIM_VERSION` 160. Golden regenerated.
