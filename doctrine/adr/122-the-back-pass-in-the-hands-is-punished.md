# ADR-122 — The back pass handled is punished (DD-102)

- **Status:** Accepted (delegated, 2026-11-28) — to be reviewed by the maintainer
- **Date:** 2026-11-28
- **Decision:** DD-102
- **Depends on:** Law 12, Law 10, ADR-045, ADR-119, ADR-063
- **Amends:** ADR-119 (closes the T17 remainder of the indirect free kick)

## The problem

T22 of the audit, crossed with the T17 remainder: `keeper.rs::keeper_meets_the_ball` treated every ball arriving at the keeper — shot, deflection, deliberate pass from a mate — as `Save` with `claim: true`. The deliberate pass to the keeper handled with the hands, which Law 12 punishes with an indirect free kick, was instead reported as an ordinary claim: the referee did not whistle and the opposing team did not restart.

## The filters

- **real match:** the finger is the pass kicked by a mate to his own keeper, the use of the hands and the point where the ball is taken; LUNA is the same keeper who saw his team's pass and chooses how to play the ball. Law 12 does not choose in his place: it only says that, if he uses his hands on that pass, play resumes with an indirect free kick for the other team.
- **LUNA:** the keeper remains the same man with his abilities; no foot is imposed on him nor is the pass taken away as an option. The fact "deliberate pass to me" is read from the flight still in progress, not from a nominal position or an engine-decided label. The rule adds no choice: it acts on the use of the hands the engine already resolves.

## Decision

1. `Keeper::is_back_pass_to` reads the `Pending` of the pass in flight: it is not a shot, not a restart, not a throw-in, the receiver is the keeper and the passer is of his team. No new number, gate or parameter.
2. If the keeper takes the ball with his hands — holds or parries it — `call_back_pass_offence` whistles the indirect free kick for the other team from the point of contact. If the contact is inside his goal's six-yard box, the kick is taken from the line of the box, at the same y, as Law 12 prescribes. No card: the back pass is a technical foul, not misconduct (ADR-119 stays unchanged).
3. The indirect restart uses the same taker, the same wall and the same wait as other free kicks. His kick carries the `indirect` flag in the `Pending`: until another man touches the ball, a goal does not count and play exits with a goal kick (Law 10). The taker can still choose the shot: it is the rule that does not count the goal, not a veto on the choice.
4. The twin `handling_a_back_pass_is_punished_but_the_same_claim_from_a_teammate_is_not` holds ball, keeper and contact fixed and changes only the pass's receiver; the twin `a_direct_shot_from_an_indirect_free_kick_is_not_a_goal` does the same on the taker's kick.

## Consequences

- `SIM_VERSION` 229, entry in `CHANGELOG-SIM.md`. The new `RestartKind::IndirectFreeKick` is a variant of the already existing `restart_pass` channel: it serves to carry the "indirect" fact to the taker's kick without a second parallel state. No new event, number or gesture.
- Base/instructed/cup L0 golden, seeds and L1 golden regenerated: the cup seed moves from 58 to 131. Measure `ds-reference 42..101` written in `L0-CALIBRATION.md` §229; each out-of-band row keeps its cause, no number taken by looking at the band (A5-bis).

## Declared limits

- The engine resolves the arrival of a back pass with the hands: the keeper's choice to play it with his feet does not yet exist. The sanction applies to the use of the hands the engine already performs; no choice is invented nor is the fact hidden behind a perception gate (ADR-062).
- The indirect restart has no dedicated event: it is a `FreeKick` with `reason: "back_pass_handled"`, like other free kicks (ADR-024).

## Rejected

- **Adding an `IndirectFreeKick` event.** No reader asks for it: free-kick counting stays single and the qualification is a field of the event, not a new type.
- **Preventing the keeper from taking the pass with his hands.** It would be a clamp on his choice under the pretext of the rule: Law 12 punishes the act, it does not forbid it (preferences-010).
- **Judging the pass from the final receiver alone.** The receiver's label is already in the flight's `Pending`; reading true positions after arrival would have introduced a second truth.
