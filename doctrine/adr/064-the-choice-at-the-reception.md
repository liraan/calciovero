# ADR-064 — The choice at the reception

- **Status:** Accepted (delegated, 2026-11-16) — to be reviewed by the maintainer
- **Date:** 2026-11-16
- **Decision:** DD-3 (the mandate of 2026-11-16, `context/STATE.md`)
- **Amends:** ADR-058 (the ball is received where it arrives)
- **Depends on:** ADR-035, ADR-049, ADR-052
- **Opened by:** OI-118 (the foot clearance almost never happens)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

In the engine a reception is only a control: whoever reaches a loose ball controls it, or touches it badly and the ball runs away (ADR-058). Choosing comes afterwards, with the ball at the foot. In a real match many balls are not controlled: they are played first time. The defender who in his own box receives a low cross or a rebound kicks it away on the volley. Foot clearances are 16.2 per match in StatsBomb open data (Liga 2020/21), headers 13.8. In the engine 133 they are 0.5 with the foot and 27.7 with the head (OI-118). The header clearance is a rule: in his own half a won high ball always goes away. The foot clearance does not exist, because there is no moment at which to choose.

## LUNA

Whoever receives a ball already chooses before touching it: to stop it and then play it, or to play it straight away. He decides from what he knows of his own touch, how hard the ball arrives and who is on him.

## Real match

- **How the actors recognise it:** the ball struck on the volley without being stopped (the clearance, the first-time pass, the first-time shot).
- **What it depends on:** the speed of the ball, the pressure of the nearest opponent, the receiver's first touch, and how much each option is worth where it arrives.
- **Who produces it:** the receiver. Not the engine and not a rule.

## Decision

1. **Before the touch, the receiver chooses** between two things:
   - **control**, and then choose with the ball at the foot, as now;
   - **play it first time**, one of the options his thinking gives him from the point where the ball arrives: the clearance, the pass, the shot.
2. **The same thinking, no weight per type** (ADR-052). Controlling is worth the best option he would have with the ball stopped, if he controls it. If his touch is not enough, it is worth losing the ball there. He knows this, because he knows his touch and sees the speed and the opponent: ADR-058, the same difficulty. A first-time option is worth like any option, with the error of the strike on a moving ball, that is the shot's run term (`kick.json` `run_error_rad`, ADR-051), already in the engine.
3. **No new number and no die.** The choice is the best of the two (`resolve_choice`, ADR-052).
4. **The header clearance becomes the same choice** for the high ball, when the aerial duel is won: stop it, head it on, clear it. This is done in a second step, with its own `SIM_VERSION`.

## Consequences

- The catalogue of gestures (`L0-match/design/ACTIONS.md`) gains first-time play. The repertoire test must see the foot clearance.
- Reception costs one more thought for whoever receives a loose ball: a cost to be measured on the match times (C2).
- SIM 134 (OI-117 (A), in `context/plans/patches/`) is applied after this, because the foot clearance comes back into existence as a choice.
