# ADR-110 — On the pass everyone reads the play that is coming (DD-52)

- **Status:** Accepted (delegated, 2026-11-23) — to be reviewed by the maintainer
- **Date:** 2026-11-23
- **Decision:** DD-52
- **Implements:** phase 3 of `PITCH-AUDIT.md` (off-ball); ADR-034 (gaze memory); OI-098
- **Depends on:** ADR-049, ADR-052 §5, ADR-058, ADR-109

## Decision

1. **The pass in flight is a scene.** While a pass is travelling, whoever sees the man it is going to (or is him) reads that mate or opponent, where he meets the ball, like the arriving carrier: defenders choose between stepping up, marking, covering, intercepting (`defend()`); mates between making themselves available, attacking depth, holding. Whoever goes to the ball gets there first, with the same run as for the loose ball. Before, whoever did not go to the ball had only one option: stay (probe: 227.000 decisions out of 300.000 during passes, 10 matches).
2. **Memory keeps the run.** Gaze records where and how a man was moving and how many ticks he has not been looked at; whoever remembers him imagines him continuing at the seen pace, for as long as he trusts a prediction (`trust_ticks`, the limit of every thought prediction, already in the engine). Before it froze him at the last gaze: in 80% of offside passes the passer saw the receiver 2-10 m further back than he was.
3. **The line read where it will be.** During a pass the offside line is read where the defenders take it in the time the ball takes to arrive.
4. **Correction:** `OFFSIDE_PERCEPTION_ERROR_CM` was 2000 (20 m) against its own comment (~2 m); now 200. It remains a declared arbitrary value (OI-098).

No new number. With LUNA: the finger is the travelling ball and the man going to meet it; LUNA is that everyone reads where the play will go and decides before it arrives. Real match: the pass is the signal for the press; mates move while the ball travels; the playmaker knows his striker has not stopped.

## Consequences

- SIM_VERSION 191 → 192. Golden regenerated; cup and penalty seeds 52, extra time 52 (draw) and 42.
- `OffBallScene.carrier_to_come`; `Memory::see_moving`, `Memory::believed`; `TeamView::new(.., ahead_ticks)`; `GroundTruth::first_to_it`.
- Twins `on_the_pass_the_defender_steps_to_the_man_it_goes_to`, `a_man_seen_running_is_imagined_gone_on`.
- Test `no_more_substitutions_than_the_laws_allow` counts the substitutions reported (Law 3), not who is on the pitch at the end (seed 47: three red cards at home). Why the order (5, 4) was not carried out remains to be understood: open OI.
- Measure 42..101: 6 out of 22; ground duels 147.8 → 172.1 (in band), fouls 23.8 → 27.5, passes 1750 → 1702; offsides 9.6 → 13.4 (with only part 1 it was 17), free kicks 31.5 → 39.1 out of band. The remaining cause of offsides: reading the line by projection along the gaze (OI-104, OI-108).

## Rejected

- Leaving "stay" as the only option on the pass: a man without a choice is not an actor (ADR-049).
- Taking movement on the pass away from mates to contain offsides: measured (6 out of 22, offsides 9), but it removes a choice that exists in real football; the cause is in the reading, not in the choice.
