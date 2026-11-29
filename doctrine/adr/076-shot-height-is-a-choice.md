# ADR-076 — Shot height is a choice (OI-100, the root that remained)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-17, from OI-100
- **Depends on:** ADR-046, ADR-047, ADR-052

## Context

The shot was always low (contact_height 0.0), apart from the chip. In a real match the shooter chooses the height according to the goalkeeper and the scene.

## Decision

1. For every post and power, besides the low shot a high candidate is
   added (contact_height 1.0), harder to place (geom 0.85) and more
   risky (risk 0.1). It wins only if the shooter reads the game and
   accepts the risk.
2. The chip stays a separate candidate.

## Consequences

- `SIM_VERSION` 159. Golden regenerated.
- The tuning of shot height (OI-100) stays open: closer shots
  are still too accurate (97% against 46% real).
