# ADR-109 — The danger left by nearer mates (DD-51)

- **Status:** Accepted (delegated, 2026-11-23) — to be reviewed by the maintainer
- **Date:** 2026-11-23
- **Decision:** DD-51
- **Implements:** phase 3 of `PITCH-AUDIT.md` (off-ball); ADR-052 §5 (the defence thinks)
- **Depends on:** ADR-049 (the off-ball act belongs to the player), ADR-052 §5, ADR-100 (the dangers read)

## Decision

In `defend()` the value of pressing the carrier and of marking a man was multiplied by a rank: 1 for the nearest, `reading × 0,5` for the second, 0 from the third onwards. The cut-off was an imposed rule: from the third man on, none of those actions existed.

Now the value is multiplied by the share of danger the nearer mates leave him, as he believes it: for each one, the probability that he will not arrive in time, with the same trust and the same believed stride of his run (`ThoughtBalance::confidence`); the product over them, because each one could take him.

    left = Π_k (1 − in_time(d_k))

No new number, the cut-off and the 0,5 disappear. With LUNA: the finger is who is nearest to the carrier or to the man; LUNA is that everyone reads how much danger the others really leave. Real match: the second man doubles up when the first risks not arriving, and lets him do it when the first is already on him.

## Consequences

- SIM_VERSION 190 → 191. Golden regenerated; cup seeds 83, extra time 54 (draw) and 42 (decided), penalties 83.
- `Target.left`, `offball::left_by_nearer`; `ds-match` calculates it from the same mates it counts for `rank`.
- Twin `the_second_man_doubles_up_only_when_the_first_may_not_get_there`.
- GUI test `the_whistles_follow_every_stop_and_the_restart`: the last stoppage of a match may have no restart (Law 7), emerged with the new seed 42 match.
- Measure 42..101: 6 out of 22, goals 10.98 → 9.78. Probe: pressing +7%, the second and third man press (before, never the third); the third stays in place 97% of the time, a correct reading of the zone.
- The rank remains for the loose ball (`goes_for_loose_ball`) and the no-carrier branch: untouched here.

## Rejected

- Keeping the cut-off: a man who cannot choose is not an actor (ADR-049).
- A graded rank with a new factor: a number without a source (A5-bis).
