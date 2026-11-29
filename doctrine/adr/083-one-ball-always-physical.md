# ADR-083 — One ball, always physical (OI-127)

- **Status:** Accepted — DD-23, maintainer chose "do the ball first" on 2026-11-20
- **Date:** 2026-11-20 (implementation before OI-100, by the maintainer's choice)
- **Decision:** a free ball keeps its physics; `Loose` is not a frozen state
- **Depends on:** ADR-044, ADR-048, ADR-058, ADR-069, ADR-080
- **Supersedes:** nothing; amends the definition of `BallState::Loose` in `spatial.rs`

## LUNA

The finger: in the 2.5D and in the TUI the dot covers the ball and it looks as if the
players pass over it without moving it. LUNA: the engine does not have one ball, it has
three objects. `Possessed` is attached to the foot and without physics, `InFlight` has
gravity and friction, `Loose` — as soon as the velocity falls below 1 cm/tick — has the
velocity zeroed and physics switched off. The ball changes nature by decree, not
because something happened on the pitch.

## Real match

There is one ball, always physical: it rolls, slows, bounces. Possession is a
relation that lasts as long as a body controls it, not a switch that
replaces the ball. When a player loses it, the ball continues with the
velocity it had. A rolling ball does not freeze at 10 cm/s: it goes
to the end of its roll. The only truly stationary ball is the one
out of play awaiting a restart, and the Law says so (ADR-080).

## Decision

1. `advance_ball` applies physics to every ball not awaiting a restart,
   including `Loose` and `Possessed`. For the latter it is in effect a no-op: the
   controller holds it at zero velocity and the next step leaves it where it is.
2. When the velocity falls below the declared threshold, the state passes from
   `InFlight` to `Loose`, but **the residual velocity is not zeroed**: the ball
   keeps rolling until the declared friction exhausts it. No new numbers:
   the threshold, the friction and the bounce remain those of `ball.json`.
3. `Loose` means "free in this tick", not "still". `waiting` remains
   the only exception: the ball is out of play and the match's step does not
   move it (SIM 150).
4. The puppet twin holds: changing only a player's reactivity or reading changes
   who takes the ball, not the ball's physics; the
   reach stays `ball_reach_cm` and `loose_control_radius_cm`.

## Consequences

One cause at a time: `SIM_VERSION` +1, entry in `CHANGELOG-SIM`, goldens, P1
`a_free_ball_keeps_rolling_after_it_slows_below_the_stop_threshold`, `fmt`,
`clippy`, `cargo test --workspace`, gate `closing`, measure 42..101 and the
authoritative table updated. No merge into `main` without authorisation.
