# ADR-119 — The throw-in is thrown (DD-99)

- **Status:** Accepted (delegated, 2026-11-27) — to be reviewed by the maintainer
- **Date:** 2026-11-27
- **Decision:** DD-99
- **Depends on:** ADR-039, ADR-040, ADR-051, ADR-062, ADR-080, Law 15, Law 10
- **Amends:** ADR-080 §Decision (the restart taker's first act of a throw-in is the throw, not any kick)

## The problem

T17 of the audit (`context/plans/CODE-AUDIT.md:179`) lists among the defects that change the match: "the throw-in is kicked; direct goal from a throw-in". `resume_restart` hands the ball to the taker (`set_pieces.rs:208-226`) and he enters the normal decision cycle: `build_choice` also offers him `Shoot`, `Clear`, `Carry` and `Hold`; the pass uses the foot, because `throw` was born only from `from_hands`, i.e. only from the goalkeeper (`thought.rs:474`). The throw-in was therefore kicked and could go straight in: Rule 15 forbids both.

## The filters

- **real match:** the finger is the throwing gesture, with both hands, from the touchline; LUNA is the same taker who reads his mates and chooses **whom** to throw to. No real player shoots at goal from a throw-in, nor kicks it.
- **LUNA:** Rule 15 fixes *which gesture* is lawful at the first touch, not *which mate* to choose: all agency remains in reading the receiver and his movement (ADR-040, ADR-052). It is not a clamp on the HOW: it is a rule of the game, like ADR-070's penalty kick and the indirect free kick when it exists. preferences-010 forbids imposed choices, not the Laws.

## Decision

1. `PerceivedScene` carries `throw_in`, read by `restart_pass` as `penalty_kick` already does for Rule 14. In `build_choice`, with `throw_in` the taker sees only the passing options (`Pass`, `Loft`, `Through`): he can choose who receives, he cannot shoot, clear, carry or stop the ball.

2. The throw-in pass uses `throw = true` in `resolve_pass`: velocity and hand skill are already declared in `kick.json` (`throw_speed_cm_per_tick`, `throw_max_cm`, the keeper's gesture), with no new number and no tuning (A5-bis). The 2 m distance stays out, as per the already closed T18/ADR.

3. `Pending` carries `throw_in`: a ball thrown into the goal without another player touching it is not a goal (Rule 15) but a goal kick — or a corner according to the last touch, already calculated by `rules::out_of_play` (Rule 10). No new event or band.

The other restarts stay as they are: ADR-080 governs the dead ball and the taker's choice, SIM 218 reports the restart kick once, the wall distance and offside do not change.

## Consequences

- Twin in `read.rs` (`a_throw_in_is_only_a_throw_to_a_mate`): same scene, same actor; with live ball he also has the shot, at a throw-in only the throw to a mate.
- Twin in `ball.rs` (`a_direct_throw_into_the_goal_is_not_a_goal`): the same crossing of the plane counts as a goal for a pass, a goal kick for a throw.
- `SIM_VERSION` +1, L0/L1 golden and seeds regenerated, entry in `CHANGELOG-SIM.md`, measure `ds-reference 42..101` in `L0-CALIBRATION.md`. Out-of-band rows are investigated, not tuned (A5-bis).

## Rejected

- **Interpreting T17 as "make restarts live balls".** The audit's text is in the list of defects: they are to be fixed, not introduced. The opposite behaviour contradicts Laws 13-15.
- **Forbidding the goal with a second post-hoc check in `ball.rs` without distinguishing the throw.** It would be a filter on the label, not a rule read from the act: the flag lives in the throw's `Pending`.
- **Adding a threshold or a "short/long throw" window.** No source gives one and it is not needed: `kick.json` already has the throw's velocity.
- **Introducing the indirect free kick in this work site.** The event ABI is closed (`event.rs`): it needs a separate doctrinal decision, not a side effect of the throw-in. T17 remains partially open on that point and on the first kick of the other restarts.
