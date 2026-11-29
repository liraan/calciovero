# ADR-086 — Control under pressure (OI-132)

- **Status:** Accepted — DD-26, maintainer directives of 2026-11-20
- **Date:** 2026-11-20
- **Decision:** the pressure of a waiting opponent puts the carrier's response
  to the test, with the same deterministic reading of the challenge
- **Builds on:** ADR-042 (contact without a die), ADR-052 (the scene read),
  ADR-084 (the possession is the movement), ADR-085 (repertoire, family 3)

## The method, not the architecture

The maintainer: "the challenge is one of the match's acts, if its way of reading the act is right use it for everything", "it holds for all acts". *[translated]* This is a
**criterion of analysis**: for every act one asks whether it has a counterpart in the
real match; if it does not, the error is sought in the simulation's logic,
not brought closer statistically. It is not a code rule: not all
acts have to go through the same function. Turning it into an architecture
would be an invention, not a decision of the maintainer's. The workflow must be carried
to the end in the decided order and must not stop for a quip.

## LUNA

The finger: the waiting opponent's foot (`Jockey`), the ball rolling
between two touches, the tick counter. LUNA: the same carrier, with his
`first_touch`, his dribbling, his body, who reads the nearby man and
chooses whether and how to keep the ball. The scene and his state change; who
he is does not change.

## Real match

A pressed player does not lose the ball only when a tackle comes in:
often he miscontrols it, the ball rolls away and it belongs to whoever
arrives. Before, the engine did not know this: `Jockey` was "no contact this time", the
carrier stayed `Possessed` until a `Challenge` arrived, however close
the opponent was. What was missing was the act, not the statistic.

## Decision

1. When an opponent within `duel.reach_cm` chooses to `Jockey`, the carrier's
   response is read by `resolve_duel`, the same deterministic resolver
   as the challenge: the bodies' forces, `first_touch`, dribbling, the space
   and the numbers already declared in `duel.json`. No die, no bonus, no
   new number, no script from the bench.
2. The resolver already knows whether the ball is under the foot (`carrier_on_ball`): between two
   touches the carrier has no response to give. This is the difference the
   twin tests, not a new threshold.
3. If the carrier does not respond, the ball **comes loose from his touch** with
   `loose_from_contact`: it is not a tackle by whoever only jockeyed, and the event
   stays a duel without a winner. The cooldown is the declared `retry_ticks`.
4. One cause at a time: no other act is touched, no other number
   enters. This is not a new gesture: family 3 of ADR-085 refers here to the note on
   control under pressure, which is the logic of the act that already exists.

## Consequences

`SIM_VERSION` +1, entry in `CHANGELOG-SIM`, goldens regenerated, twin
`pressure_tests_the_carrier_answer_not_the_mans_tackle` (same carrier,
same still presser, only the ball's position changes), `fmt`, `clippy`,
`cargo test --workspace`, gate `closing`, the maintainer's visual judgement. The seeds
are not reduced and the assertions are not weakened. No merge into `main`
without authorisation.
