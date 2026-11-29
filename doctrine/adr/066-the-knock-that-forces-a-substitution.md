# ADR-066 — The knock that forces a substitution

- **Status:** Accepted (delegated, 2026-11-16) — to be reviewed by the maintainer
- **Date:** 2026-11-16
- **Decision:** DD-8, from decision Y (`context/plans/DECISIONS-2026-11-15.md`), point 1
- **Closes:** OI-110 (the knock)
- **Depends on:** ADR-035 (no dice), ADR-021 note (Law 12 applied objectively), ADR-063 (the plugins' contract)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

In the engine a contact can be a foul, with its card, but no contact hurts anyone. The characteristic `injury_proneness` exists and has no consumers. The maintainer's decision Y wants the knock that forces a substitution in L0, read from the force of the contact and the player's body, with the frequency measured on the effect as grade 2. The duration and type of the injury stay in L1.

## LUNA

A body that breaks changes the match: the side loses a player it did not choose to take off.

## Real match

- **How the actors recognise it:** the player stays down, the referee stops play, the bench has to replace him.
- **What it depends on:** the force of the contact and the body of the one who suffers it.
- **Who produces it:** the challenge, not the engine and not a die.

## Decision

1. **The force of the contact** is the speed at which the opponent arrives in the foul, in thousandths of the reference speed. It is the same fact Law 12 reads for the card (`FoulFacts.approach_milli`).
2. **The body weights it:** force × (0.5 + `injury_proneness`). If the product reaches the threshold `knock_force_milli` (`balance/knock.json`), the player cannot continue. No dice: the same contact on the same body always gives the same outcome. The fact is the `Injury` event, at its tick, with who caused it and the force.
3. **He goes off at the first stoppage.** A man from his bench in the same role replaces him (the goalkeeper with the goalkeeper), otherwise any outfield man. If the substitutions are used up, or there is nobody to bring on, he still goes off and the side stays with ten men (Law 3). The forced substitution comes before the planned ones, whether ordered or decided by the coach.
4. **The threshold is grade 2, fixed on the effect.** The effect is substitutions made before the 45th minute not following a sending-off of the same side: in a real match almost all of them are forced. In Serie A 2017-18 (Wyscout) they are 0.19 per match in matches with an even id and 0.25 in those with an odd id.
   - **Fixed on:** the 120 even seeds of the engine (42-281), 0.19 knocks per match in the first half.
   - **Verified on:** the 120 odd seeds, 0.19 against the real 0.25. The two real halves also differ by 0.06: that is sampling, about 0.035 per half.
   - **Consistency with the UEFA study on injuries in elite clubs** (Ekstrand, Hägglund and Waldén 2011): 27.5 injuries per 1000 match hours, about 0.9 per match, almost all from contact. Not all force a player off at once.
5. **The plugins' contract** (`ds_match_api::World`) has two new methods: `knocked` (the men of a side stopped by a knock, still on the pitch) and `carry_off`.

## Consequences

- `injury_proneness` has its consumer (RULES D3).
- The knock is born only from whistled fouls. Today the engine whistles 13.9 per match against the real 26 (OI-114): if fouls rise, the threshold must be refixed with the same procedure, not tweaked.
- Contacts without a foul hurt nobody; a real match has them (Ekstrand: about half of contact injuries are not fouls). This is a declared limit, to be taken up again with the contacts model.
- In the 2.5D the `Injury` event has its row in the event → animation table (ADR-065): the dot stays on the ground and gets up slowly.
- L1 receives the fact (who, when, the force) and makes of it an injury with its duration.
