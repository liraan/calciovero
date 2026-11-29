# ADR-102 — Winning the ball does not excuse the press (DD-44)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-44
- **Implements:** OI-114 (grade-2 proposal, approved by the maintainer on 2026-11-22)
- **Depends on:** ADR-021 (the referee applies the Laws), ADR-035 (no dice), ADR-039 (read/choose/contact/band), ADR-042 §4 (the foul's band), ADR-043 (the actor decides)

## Decision

A ground contact in which the defender *presses* the carrier can be a foul even if the defender wins the ball. The roots stay the same as for a tackling foul — aggression, emotional control, technique, arrival speed, entry from behind, sliding — and Law 12 remains applied by the referee. What changes is the threshold: the press has its own threshold, derived from the StatsBomb share of 6,6% of presses that end in a foul, not from the tackling band.

With the two filters: the **finger** is the contact, the distance and angle of arrival, the tick, the `Duel` event and the `Foul` that follows; **LUNA** is the same defender who chose *how* to press and the referee who, without looking at the act's label, applies the Law to the contact. The player receives no order and no limit: he can press, slide, stay in front; the foul is the consequence of the way he does it.

The threshold is a new grade-2 number, with a source: 6,6% of presses (StatsBomb, Liga 2020/21, 20 matches: 20,6 fouls in 314 presses). On the engine's matches press-contacts are about 173 per match; 6,6% are about 11 extra fouls. On contacts won by the defender the band of ADR-042 cuts them to 675 milli: it is the value that leaves out 93,4% of contacts, written in `balance/duel.json` with the derivation.

## Consequences

- `DuelBalance::foul` takes `ChallengeFacts::pressing` and chooses between `foul_threshold_milli` (800, the tackle not won) and `foul_press_threshold_milli` (675, the press that wins). The orchestrator distinguishes the two cases in the same `resolve_duel`: the tackling foul stays where it was, the pressing foul is added only on a contact won by the defender and not loose, without double counting.
- `jockey_pressure` in `ds-match` no longer throws away `foul_committed`: if the press band reaches the threshold, it emits the contact and passes the facts to `apply_foul`, which calls the card, the advantage and the Law 12 punishment. The goalkeeper is untouched: the threshold is for ground contacts.
- The twin `a_press_that_wins_the_ball_can_still_foul` has the same won contact and changes only emotional control: the more impulsive one fouls, the calmer one does not; read as a tackle, the same band stays below the tackling threshold.
- If fouls rise, `knock.json` remains tuned on the old count and must be fixed with the procedure of ADR-066, not with a number adapted to the metric being judged (A5-bis).
- Yellow cards rise as a declared consequence of the new foul population (the maintainer kept them out of the decision): they are observed in the measure, not tuned.

## Rejected

- Giving the foul to `Jockey` with the tackling band (SIM 134 trial): whoever stays in front goes slowly and the band never reaches 800; no extra fouls. That is why the threshold is its own and derived from the real share.
- The duel for the loose ball in the same tick: tried and removed, it did not explain pressing fouls.
- The 6,6% as a threshold (66 milli): it confuses an event share with a band; the threshold must be derived from the band's distribution, not written as if it were the percentage.

## Dated notes

- **2026-11-22 — Status: accepted (delegated, DD-44).** The maintainer approved "ok to the derived threshold". Implemented with SIM 186.
