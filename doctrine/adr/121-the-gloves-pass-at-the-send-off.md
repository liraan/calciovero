# ADR-121 — The gloves pass at the sending-off (DD-101)

- **Status:** Accepted (delegated, 2026-11-28) — to be reviewed by the maintainer
- **Date:** 2026-11-28
- **Decision:** DD-101
- **Depends on:** Law 3, Law 12, ADR-063, ADR-120
- **Amends:** ADR-120 (closes the S8/T22 remainder of the keeper sent off mid-match)

## The problem

T22 of the audit, remainder of S8: if the keeper was sent off (or carried off) during play, the gloves stayed with the old number until the stoppage. `bench.rs::keep_a_keeper` only ran inside `substitute_due`, when `self.stoppage`: until the whistle nobody was in goal, and the in-play readers still looked for the keeper in the formation's eleven. Every shot straight at the mirror became a goal, even with a mate three metres from his own line.

## The filters

- **real match:** the finger is the red card and the keeper coming off; LUNA is the team which, by Law 3, must always have a keeper. The gloves pass when the man goes off, not when the referee whistles any stoppage: the time between the two events is real play, not an interval.
- **LUNA:** the man who takes the gloves is already on the pitch and remains the same player: what changes is the task, not the identity, ability or choice. No gesture is imposed on him, nor are his options removed: the rule only says who defends the goal, as `keep_a_keeper` already did at stoppages.

## Decision

1. `SpatialState::send_off` passes the gloves immediately when a team's keeper goes off: the on-pitch mate closest to his own goal takes them, with the same criterion and the same slot tie-break already used at stoppages. No new number, threshold, role or option.
2. `SpatialState::goalkeeper(home)` is the truth of the current keeper: the in-play reader (ball in goal, incoming ball, duel, header, carrier scene, restart, denial of a chance) reads that, not the first in the squad list. The squad remains the formation; the keeper change in `bench.rs` remains the moment the declared eleven is updated.
3. The twin `the_gloves_pass_at_the_send_off_not_at_the_stoppage` holds the twenty-two fixed and changes only who is sent off: if the keeper goes off the gloves go to the mate closest to the goal, if someone else goes off the geometry is unchanged.

## Consequences

- `SIM_VERSION` +1 and entry in `CHANGELOG-SIM.md`; no new event, field, parameter or gesture, no number taken from the band (A5-bis).
- The five golden and cup seeds contain no keeper sending-off: hashes and seeds stay identical, only the comments citing the version are updated. Measure `ds-reference 42..101` written in `L0-CALIBRATION.md` §228; each out-of-band row keeps its cause.

## Rejected

- **Waiting for the stoppage, then changing the eleven.** It was the defect: Law 3 does not suspend play for a sent-off keeper, and an immediate shot could find no man in goal.
- **Letting the sent-off keeper choose the mate.** He is no longer on the pitch and has no scene: choosing who takes the gloves is a team rule, already written in `keep_a_keeper`; inventing another would be a number or a preference without a source.
- **Adding a `KeeperChange` event.** No reader needs the event: the keeper's state is already read from `spatial`, and a new event would change the story without correcting the play.
