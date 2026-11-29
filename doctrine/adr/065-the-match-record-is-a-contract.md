# ADR-065 — The match record is a contract

- **Status:** Accepted (delegated, 2026-11-16) — to be reviewed by the maintainer
- **Date:** 2026-11-16
- **Decision:** DD-6, from decision U (`context/plans/DECISIONS-2026-11-15.md`; the mandate of 2026-11-16, `context/STATE.md`)
- **Amends:** IDEA-INFRA-018 (the tick record was "derived, never saved"); `L0-match/specs/07-save-minimal.md` (the save gains an optional field, schema v3)
- **Depends on:** ADR-048 §4 (the ball's physics as data), ADR-055 (the GUI behind the view model), ADR-061 (Android is the same game)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

The views (the character 2D, the GUI's 2.5D, one day 3D) draw the tick record: where the twenty-two and the ball are, ten times a second, who has the ball, the score, the events born in that tick (`ds-match/src/record.rs`). Until now the record did not go into the save: it was regenerated from the seed. That works as long as the engine is the one that played the match. With a new engine the same match, from the same seed, is another match (`can_replay()` is false): the saved result stays, but the match can no longer be watched. In addition the 2.5D made the ball fly between two ticks with today's engine gravity, not with the gravity of the match. The maintainer's decision U makes the record a public contract.

## LUNA

A played match is a fact: it stays as it was; whoever watches it afterwards sees that match, not another one replayed by a different engine.

## Real match

- **How the actors recognise it:** the match watched again, the highlights, the goal seen again the day after; it is the same match they played.
- **What it depends on:** only on what happened on the pitch, recorded. Not on today's engine.
- **Who produces it:** the match itself; the views only show it.

## Decision

1. **For finished matches the save holds the tick record, compressed.** `MatchSave.record: Option<PackedRecord>`, with `MatchSave::with_record`. The save schema goes from v2 to v3. The field is optional: a v2 save does not have it and loads as it is, with no migration; the test `a_v2_save_still_loads` proves it. A record from a different engine than the save is rejected (`SaveError::RecordMismatch`). The compression: column by column (each field of all the ticks together); each value as a difference from the prediction (the previous value; for positions the previous value plus the last step); zig-zag varint; then deflate (`miniz_oxide`, pure Rust, pinned version) and base64, because the save is JSON. A match from seed 42 goes from 131 MB of JSON to 1.9 MB, base64 included. The match comes back identical, tick for tick (`a_match_comes_back_exactly`).
2. **A version of the record format, separate from `SIM_VERSION`:** `RECORD_FORMAT_VERSION` (v1 is the `TickRecord` fields at SIM 137). The engine can change the football without changing the shape of the record, and every record carries the version with which it was written. The rules:
   - **a new field is optional only:** it is a new column at the end, read only by records of the format that has it; an older record gives it its fallback value, and the view draws its fallback behaviour;
   - **a field is not removed and does not change meaning:** that would be a new format, with its own migration;
   - **a format newer than the build's is rejected,** not misread (`RecordError::FormatTooNew`);
   - **damaged data is an error,** never a panic nor a wrong match.

   The first 30 ticks of seed 42 in format v1 are frozen in `ds-match/tests/fixtures/record-v1.json`: if the format changes without its version, `the_v1_record_still_reads` fails.
3. **The event → animation table, with a fallback pose** (`tools/ds-gui/src/animation.rs`). Every event type has its own row. Events without a gesture of their own get the fallback pose `Rest`: the man as he is, running or still, never an invented gesture. The table is a `match` with no catch-all arm, so a new type does not compile until it has its row. The test `every_event_type_has_its_row` reads the event types from their source and fails if one is missing. Eleven types move a body, as in the `DESIGN.md` table; the other twenty-two have the fallback pose.
4. **The physical parameters in the record header:** `RecordHeader { format_version, sim_version, physics }`, where `physics` is `RecordPhysics`:
   - the ticks per second;
   - the ball from `balance/ball.json` (gravity, friction, restitution);
   - the pitch in metres.

   The 2.5D makes the ball fly between two ticks with the record's gravity, not with today's engine's.
5. **The engine is never changed for the view.** A new field in the record comes from a change in the football, with its own ADR and its own `SIM_VERSION`; then the record carries it and the view shows it. The views (2D, 2.5D, 3D) depend only on the record format, never on the engine.

## Consequences

- This ADR does not change the football: no `SIM_VERSION`, the three goldens identical. The record does not enter the state hash.
- A save of a match with a record weighs about 2 MB. A season with one's own team's matches (38, plus the cups) is under 100 MB. Other teams' matches are not recorded: only the result and the events remain for those. If the weight matters, the choice of which matches to keep goes to the player (ADR-049).
- `ds-demo --save` saves the record. `--load` warns that the played match is preserved when the engine has changed. A view that shows it on screen from a save is the next step, with the career (L1).
- The move of the save to `postcard` (spec 07) stays open and does not change with this ADR: the packed record is already binary, inside a string.

## Rejected alternatives

- **Replaying from the seed with the old engine:** that would mean keeping every engine of every version inside the game.
- **The record as compressed JSON:** 9.2 MB per match against 1.9 MB, and a JSON that changes shape with every new field.
- **A new save version at every new record field:** it ties two things that change for different reasons. The record format version exists for this.

## Dated notes

- **2026-11-16 — the match's future inputs** (the L2 plan, `context/plans/L2.md`, decisions AZ and BB): the pitch measurements and surface (0.4, grade-1 physics: the real measurements, the surface coefficients from the regulations and the studies) and the understanding of every pair of teammates (0.4, the precision with which one imagines the other's movement when choosing the pass, grade 2 on the effects from the studies). They enter the match contract when their block arrives, each with its own `SIM_VERSION` and, if the record has to carry them, with a new optional field and its `RECORD_FORMAT_VERSION` (§2). They are not in today's L0 list.
- **2026-11-17 — the size, with the small steps** (ADR-069, `SIM_VERSION` 147): the packed record of a match is about 2.3 MB (it was 1.9): the bodies move more continuously, and their columns compress a little less. The format is the same.
