# ADR-072 — One act, one event: the cross is a pass

- **Status:** Accepted (2026-11-18)
- **Date:** 2026-11-18
- **Decision:** A3 of the mandate (maintainer, 2026-11-18): "one act, one event; the qualifier is a field, not a second event". *[translated]* Replaces the double `Pass` + `Cross` event emitted today for the same kicked ball.
- **Depends on:** ADR-065 (the record is a contract), ADR-051 (every gesture has its roots), ADR-063 (the match split into plugins).

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

For the same kicked ball the engine today emits two events in the chain:
`EventType::Pass` (from `classify`, `ds-match/src/fact.rs`, for `TrajectoryKind::Pass`)
and `EventType::Cross` (from `tell_cross`, `ds-match/src/plugins/technique.rs`,
when `is_cross` is true). The narrative shows both; `ds-stats` counts `Pass`,
so a cross is counted twice. A cross is a pass with a target and a foot: it is one act, not two.

## Decision

1. One act, one event. `tell_cross` no longer emits a separate `EventType::Cross`.
2. The `Pass` carries the qualifier as a field: `"cross": true|false` and, when true, `"foot": "<name>"`.
3. `ds-narrative` says "crosses" if `"cross": true`, "passes" otherwise.
4. `ds-stats` counts a pass only once; crosses are read from the field, not from a second event.
5. `EventType::Cross` stays in the enum, deprecated and not emitted from SIM >= 153. No new code constructs it. It is removed only with a contract change declared in ADR-065.

## Consequences

The golden changes: a `SIM_VERSION` bump, `EXPECTED` regenerated in
`ds-match/tests/golden_l0.rs`, an entry in `L0-match/CHANGELOG-SIM.md`.
The event contract (ADR-065) holds: the `Pass` payload grows,
the shape of the chain does not. A twin test protects it: the same pass,
one inside the opponents' box -> `"cross": true`, one outside -> `"cross": false`.

## Rejected alternatives

- `classify` emits `Cross` instead of `Pass`: a cross is a pass, not a separate type; it would break the pass count.
- Two events: it violates "one act, one event" and inflates the pass count (B2).
- Removing `EventType::Cross` now: it breaks the logs of earlier SIMs; it stays deprecated and is removed with ADR-065.
