# ADR-120 — The card says why it is red (DD-100)

- **Status:** Accepted (delegated, 2026-11-28) — to be reviewed by the maintainer
- **Date:** 2026-11-28
- **Decision:** DD-100
- **Depends on:** Law 12, ADR-114 (`LineupAnnounced` and the season's events), ADR-116
- **Amends:** none

## The problem

T22 of the audit and item 9 of the `HANDOFF.md` §4 queue: the engine writes only `{"color": "red"}` for every sending-off. That a red is a second yellow can only be deduced by cross-referencing two events of the same match, and a match's bundle should not force whoever reads it to redo the referee's decision (`ds-discipline` does this today, and declares it in `CHANGELOG-SEASON.md` §6 with the CGS source).

## The filters

- **real match:** the finger is the card shown at that moment; LUNA is the referee who has already seen the first yellow and knows why he is taking out the red. The reason is part of the act, not an inference of the report.
- **LUNA:** the player's choice does not change: the flag is written where the decision is already taken, in the same place where `card_after` turns the second yellow into red. It adds or removes no options.

## Decision

1. A red carries `second_yellow: bool`: `true` only when Law 12 has converted a second caution, `false` for a straight red. The yellow stays `{"color": "yellow"}` with no new fields.
2. Season discipline keeps deducing the second yellow from the events: no L1 contract change, no value read from the card count (A5-bis).
3. The twin in `laws_hold.rs` requires every red in the record to agree with the same man's cautions; the unitary guard in `referee.rs` covers the three forms of the field.

## Consequences

- `SIM_VERSION` +1 and entry in `CHANGELOG-SIM.md`; no new event, threshold or choice, no number taken from the band (A5-bis).
- The state hash does not change: L0/L1 golden and seeds remain valid, only the comments citing the version are updated. Measure `ds-reference 42..101` written in `L0-CALIBRATION.md` §227; out-of-band rows keep their already declared causes.

## Rejected

- **Making `ds-discipline` read the flag.** It would be an L1 contract change without a defect: the current deduction is correct and declared.
- **Adding the field to the yellow too, with `false`.** It would change the record of every caution to say something the colour already says.
- **Recomputing the golden or looking for a new seed.** The simulated behaviour is identical; only what the card reports changes.
