# ADR-078 — The keeper's depth is read, not fixed (L0-CLOSE 10d)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-19, from L0-CLOSE 10d
- **Depends on:** ADR-045, ADR-051, ADR-063

## Context

The L0 Audit (item 10d) flagged the keeper "without cause": positioning at
the shot, the read depth and coming off for a pass were fixed geometry.
Every keeper advanced by the same `advance_cm * t`, whatever his
reading of the game.

## Decision

1. The off-line depth is `advance_cm * t * read`, where `read` is the
   goalkeeper's reading of the game (`game_reading`), `t` the ball's
   closeness to the goal and `advance_cm` the budget from `keeper.json`.
2. Whoever reads the game comes off to narrow the angle and cover the space
   behind the defence; whoever does not read it stays on his line, ready to
   react to the shot.
3. The choice stays the keeper's: no script, no die. The depth
   is still limited by `depth_share_milli` (ADR-051).

## Consequences

- `SIM_VERSION` 161. Golden regenerated.
- The tuning of the `keeper.json` numbers stays with L3; here the cause changes,
  not the number.
