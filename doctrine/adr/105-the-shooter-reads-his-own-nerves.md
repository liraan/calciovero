# ADR-105 — The shooter reads his own nerves (DD-47)

- **Status:** Accepted (delegated, 2026-11-22) — to be reviewed by the maintainer
- **Date:** 2026-11-22
- **Decision:** DD-47
- **Implements:** the shortlist of phase 2 of `PITCH-AUDIT.md`: composure in the shot's read
- **Depends on:** ADR-046 (the shot phrase), ADR-052 (the value of an option), ADR-057 (composure modulates kick pressure), ADR-087 (do not reopen `error_pressure_rad`)

## Decision

The carrier who chooses the shot reads how much pressure would disturb **his own** kick, with the same composure the engine will apply when executing it (ADR-057). There is one formula, in `ds_calculator::kick::KickBalance::pressure_nerves`: `2 (1 - composure)`. The factor passes into the perceived scene as `own_nerves` and modulates only the pressure term of the error the shooter expects, both when choosing how much to open the angle (`aim_inside`) and when evaluating his own dispersion (`own_spread`).

With the two filters: the **finger** is the nearest opponent's pressure, the distance from goal, the angle, the foot, the power, the tick; **LUNA** is the same player who knows how calm he is and who, with that self-knowledge, chooses among the same options as before. What changes is *how much* the shot is worth to him, not *which* options he has, not the act's label, not the kick's physics and not the rule. Someone nervous with a man on him reads a shot as harder and may choose differently; someone calm reads it as easier. No clamp on the choice, no new weight, no number in `balance/` touched (A5-bis).

The reason is not a metric's band but an internal coherence: the engine already makes composure felt at the moment of the kick (ADR-057, SIM 132), while the player, an instant earlier, chose as if he always had average composure. His reading and his execution must belong to the same man.

## Consequences

- SIM_VERSION 186 → 187: with the same seed and inputs behaviour changes. Golden and seeds regenerated once, with an entry in `CHANGELOG-SIM.md`.
- `own_nerves = 1.0` (composure 0,5) reproduces the previous reading exactly: the correction is not a tuning touch-up.
- Twin `the_nervous_shooter_reads_his_own_shot_worse_under_pressure`: two identical shooters, differing only in the composure they know; with a man on him the nervous one assigns the shot a lower value, without pressure the two values stay equal.
- No event, card or record number changed: `ds-reference` re-reads the same match without adapting bands.

## Rejected

- Changing `error_pressure_rad` in `balance/kick.json`: it is ADR-057's declared number and ADR-087 forbids reopening it to tune metrics.
- Adding a "nerves" weight in `shot_choice.json`: composure is already a player latent and its rule already exists in ADR-057; a new weight would be a second source for the same fact.
- Making the shooter read the opponent's or a mate's composure: it remains a reading of self, like fatigue and foot.

## Dated notes

- **2026-11-22 — Status: accepted (delegated, DD-47).** No new number, no choice imposed: the factor the engine already applies to the kick enters the reading that precedes it.
