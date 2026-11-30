# ADR-125 — The day that breaks the muscle

- **Status:** Accepted (delegated, 2026-11-30) — to be reviewed by the maintainer
- **Date:** 2026-11-30
- **Decision:** DD-124, from decision AB (`context/plans/DECISIONS-2026-11-15.md`) and decision BM (`context/plans/L1-COACH-STUDY.md` §8, answer 3; ring 4 of §7)
- **Depends on:** ADR-035 (no dice), ADR-066 (the knock that forces a substitution), ADR-112 (the vault stays shut), ADR-060 (characteristics do not change in L1)
- **Implements:** `L1.md`, "Body": "the injury as a consequence of a cause (the knock in the match, the load, fatigue), never a draw, with its ADR"

## Context

`ds-body` carries every player's fatigue and muscle damage from one match to the next, adds the load of each training day (`ds-week`, `TrainingLoad`) and recovers both each morning with the times of the sources (`L1-season/balance/body.json`). Nobody gets injured between matches: a body can be emptied by a packed calendar and still never break. The only injury of the game is L0's knock (ADR-066), which ends the match but has no duration in the season. Decision AB says injuries come "when the day's load exceeds the day's capacity"; decision BM confirmed it and excluded the acute:chronic workload ratio.

## LUNA

The finger is the injury count; the moon is the same body that, on a given day, is asked for more than it can give. A coach who rotates is not avoiding a die: he is protecting a muscle that is still damaged.

## Real match

- **How the actors recognise it:** the player stops during the session or the match with a muscle pain, without contact; the medical staff says how many days he is out.
- **What it depends on:** what the day asks of the muscle (the match, the session) against what the muscle can give that day (the damage it still carries, the player's body).
- **Who produces it:** the load of the day on that body, not the engine and not a die.
- **Sources:** Dupont et al. 2010 (*AJSM* 38(9)): with two matches a week performance holds but injuries rise from 4.1 to 25.6 per 1000 hours; Carling et al. 2015: the risk is about three times higher in the last 15 minutes of the second of two close matches. The acute:chronic ratio (Gabbett 2016) is not used: Impellizzeri et al. 2020 show spurious correlations and arbitrary thresholds (`L1-COACH-STUDY.md` §2.1). Severity classes: Fuller et al. 2006, consensus statement on injury definitions in football (*BJSM* 40(3)) *(to verify: the class bounds)*. Real incidence and the share of muscle injuries: the UEFA Elite Club Injury Study (Ekstrand, Hägglund, Waldén 2011, *BJSM* 45(7) and *AJSM* 39(6)) *(to verify: the numbers, before the threshold is fixed)*.

## Decision

1. **The day's load is the muscle damage the day adds,** the same number `ds-body` already carries: the match's damage at the final whistle (`MatchPlayed`, `bodies`) and the training's (`TrainingLoad`). No second measure of load is introduced.
2. **The day's capacity is what the muscle can still take:** the damage it carries that morning, after the recovery of the sources, is what it has already spent. The body weighs it with the same form as the knock (ADR-066 §2): the damage at the end of the day × (0.5 + `injury_proneness`). If the product reaches the threshold `muscle_limit` (`L1-season/balance/body.json`), the muscle breaks that day. No dice: the same body, the same carried damage and the same day give the same outcome.
3. **The characteristic stays in the vault.** `injury_proneness` is read only where the vault is opened (`ds-orchestrator`, ADR-112), as the coach's roots are; `ds-body` receives the weight, never the characteristic.
4. **The injury is an event with its cause.** `Injury` with the player, the day, the cause (`load_match`, `load_training`, or `knock` from L0) and the days out; `Recovered` on the day he is available again. An injured player cannot be listed (the twin "no formation with an injured player" of `L1.md`).
5. **The days out come from how far the limit was passed,** read into the severity classes of the consensus (minimal, mild, moderate, severe) with the bounds of the source. The mapping from the excess to the class is fixed once, before measuring, and is the same for every player. L0's knock (ADR-066) gets its days out the same way, from the force of the contact over its threshold.
6. **The threshold is grade 2, fixed on the effect,** as ADR-066's: the effect is non-contact muscle injuries per team per season in the real source. It is fixed once from the source, never by looking at another metric (A5-bis). **Until the source numbers are verified the threshold is not set and the injury stays off**: the mechanism is built and tested, the module does not break anyone.
7. **It switches off with the body** (`Tier::Recommended`): with the body off nobody is injured between matches, as today.

## Twins (the puppet test)

- The same day, the same load, two bodies identical except `injury_proneness`: only the more fragile one can break.
- The same body, two days identical except the load (a match against a recovery session): only the heavier day can break it.
- The same squad over the same fortnight, once with one match a week and once with two: the second has more injuries (the direction of Dupont 2010, a check, not a number to reach).
- The same excess over the limit gives the same days out to two different players.

## Consequences

- The coach's rotation (ring 2) gains its real cause: playing a damaged man raises his chance of breaking, without any rule telling the coach so.
- The injury duration of L0's knock is no longer missing in the season.
- Open: the return to play after a long injury (match rhythm, `L1.md` "Body", next ring), and the medical staff as people (L2, decision AB/AF).
