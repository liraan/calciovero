# ADR-123 — The clearance reads the gloves, not the slot (DD-103)

- **Status:** Accepted (delegated, 2026-11-28) — to be reviewed by the maintainer
- **Date:** 2026-11-28
- **Decision:** DD-103
- **Depends on:** Law 3, ADR-121, ADR-051, ADR-063
- **Amends:** ADR-121 (closes the last T22 remainder of the keeper read by slot)

## The problem

T22 of the audit: `technique.rs::play_clearance` calculated the pressure on the kicker by skipping `players.iter().skip(1)`, i.e. the first man of the squad list. As long as the squad coincides with the eleven on the pitch that is the keeper, who on his own line does not press the kicker. After SIM 228 the gloves pass immediately to the man closest to the goal when the keeper goes off during play, while the squad list is updated only at the stoppage: until the whistle the first in the squad is an outfield defender and the true keeper is someone else. The clearance kept not feeling the first man's pressure and feeling the keeper's, the opposite of what is on the pitch.

The other two T22 items (`denial` and wall) are already closed by ADR-121: `referee.rs::denial` and `set_pieces.rs::form_wall` read `spatial.goalkeeper`. This ADR closes the third.

## The filters

- **real match:** the finger is the man who at that moment has the gloves and has moved close to the kicker; LUNA is the same kicker who, with the same technique, feels the pressure of whoever is on him and chooses how to clear. The fact that the keeper does not press when he is on his line comes from where he stands, not from his shirt number.
- **LUNA:** no gesture, option or ability is taken from the kicker: only which opponent enters the pressure calculation his kick already uses changes. The man who took the gloves remains the same player, with his identity and his choices.

## Decision

1. `play_clearance` excludes from the pressure calculation
   `self.spatial.goalkeeper(...)` — the current keeper — instead of the first
   man of the squad list. No new number, radius, threshold or parameter.
2. The twin `the_clearance_pressure_follows_the_gloves_not_the_slot` holds kicker, ball and opponents fixed in the same positions: only who has the gloves changes. With the old `skip(1)` the two kicks are identical; with the current keeper's reading the pressure changes and the kick comes out different.

## Consequences

- `SIM_VERSION` 230, entry in `CHANGELOG-SIM.md`. No new event, field, number or gesture; no value taken by looking at the band (A5-bis).
- No golden or cup seed contains a keeper change during play: hashes and seeds stay identical, only version comments updated. Measure `ds-reference 42..101` written in `L0-CALIBRATION.md` §230; each out-of-band row keeps its cause.
