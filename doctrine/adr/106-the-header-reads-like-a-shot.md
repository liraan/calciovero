# ADR-106 — A header in the box is read like a shot (DD-48)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-48
- **Implements:** phase 2 of `PITCH-AUDIT.md`: header in the box, shot under pressure
- **Depends on:** ADR-042 (aerial duel), ADR-046 (shot phrase), ADR-052 (option value), ADR-054 (contact), ADR-057 (composure), ADR-087 (minimum error distance)

## Decision

When the winner of an aerial duel is in the opposing box, he chooses the header by reading the same scene as a shot: post, keeper, contact pressure, own composure. The physics of the header uses `resolve_shot` with `is_header=true`: the error derives from `heading` (not from the foot), there is no run, body crossover or stride phase; power and height remain the player's choices. No new number, no clamp, no option removed.

With LUNA: the finger is the high ball, the contact, the keeper's position, the distance and the tick; LUNA is the same player who reads the goal and chooses where and how to head it, with his own skills. The rule and the event stay the same (`Shot`/`Header`).

## Consequences

- SIM_VERSION 187 → 188. Golden and seeds regenerated.
- Twin `a_header_in_front_of_goal_is_a_shot_choice`: the read returns a header candidate aimed in front of the goal.
- `ShotContext.is_header` distinguishes the header from the foot shot; `ShotType::Header` remains derived.

## Rejected

- Leaving the header fixed at the centre: it ignores the player's reading.
- Introducing a separate header formula: it would duplicate the shot model without a new cause.
