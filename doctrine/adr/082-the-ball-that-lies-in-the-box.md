# ADR-082 — The ball that lies in the box (OI-126)

- **Status:** Accepted — DD-22, maintainer chose A on 2026-11-20
- **Date:** 2026-11-20 (accepted 2026-11-20; implementation after the angular ADR of OI-100)
- **Decision:** what a loose ball in the penalty area is *for the players*, and who goes to it
- **Depends on:** ADR-041 §5, ADR-058, ADR-051, ADR-049
- **Supersedes:** nothing

## LUNA

The finger: in the 2.5D and in the TUI the dot covers the ball, so it looks as if the
players pass over it. LUNA: none of them treats it as **his own**.
A ball lying on the ground in the box is not an object waiting for someone to pick it up
in passing: it is a situation each player reads — who gets there first, whether
a team-mate is better placed, how much it is worth for the side to take it now. The
red 10 who approaches and moves away and the blue 8 who runs through it without
moving it are the same tendency: **the ball belongs to nobody, so nobody
acts to have it**.

## Real match

A fan recognises that in the box a loose ball is taken at once: whoever is a
metre away controls it, whoever is further away realises someone else will take it and moves
off. No professional defender sees a stationary ball 1 m away and turns
back. The measure of the defect is already in the engine: `ds-reference scene` seed 42
reports *free slow ball taken at once* 85.7% (42 out of 49) — 7 slow balls within
a player's reach are not taken on the next tick. This is not a number to
calibrate: it is the trace of the wrong behaviour.

## The tendency, not the script

No die, no bonus, no new number, nobody reading Plane A.
The cause must lie in each individual player's thinking: from his perception
(who is near the ball, who can reach it, where the opponents are) and from
his characteristics already present (reactivity, reading of the game, speed) the
choice to go for it must arise on its own. The puppet twin must hold: if
we change only who takes the ball without changing what the player sees or
imagines, it is a puppet and the decision is rejected (ADR-071, DD-19).

## Model choices

1. **A — The loose ball is whoever reads he can reach it.** Every player sees
   it as available; whoever judges he will arrive before anyone else goes to
   take it, the others read that he is going and act accordingly. It uses the
   perception and reach already present (`ball_reach_cm`,
   `loose_control_radius_cm`), no new numbers. It changes the reading, so
   it passes the puppet test.
2. **B — The loose ball stays with whoever kicked it.** The duty to recover it
   remains with the side that touched it last; the others leave it. It is a
   possession rule, not something a player sees: it explains the real match less
   and risks the puppet.
3. **C — The engine assigns it to the nearest.** No reading, only geometry:
   that is exactly the forbidden puppet, rejected.

## Recommendation

**A**, to be implemented only after checking on the observed tick whether the block is
in the player's reading or in an in-play restart (`waiting`): in the latter
case the ball is out of play and this is not the cause.

## Consequences if accepted

One cause at a time, after the still-open decision on the shot's angular error
(OI-100): `SIM_VERSION` +1, entry in `CHANGELOG-SIM`, puppet twin,
golden, targeted test, `fmt`, `clippy`, `cargo test --workspace`, gate `closing`,
measure 42..101, update of the authoritative table. No merge into `main`
without authorisation.

## Outcome of the verification (2026-11-20, after SIM 171)

The verification asked for by the recommendation was done on the state of
the simulation, not only on the shape of the report:

- the 110-tick block at tick 56038 of seed 42 is not a loose ball in
  the box: it is the stoppage for the kick-off. The ball is at `(5250, 3400, 0)`,
  `carrier = None`, `waiting = Some`, `restart_pass = Some(KickOff)`; everyone
  reads `dead_ball = true` and `loose_ball = None`, so `GoToBall` is not
  chosen (`offball.rs:267`), and `control_loose_ball` is blocked in turn
  (`technique.rs:860`). The ball is out of play: for the recommendation
  **this is not the cause**.
- *free slow ball taken at once* counts `InFlight` balls that roll
  (passes in progress and loose balls from a contact), not stationary `Loose`
  balls: on seed 42, SIM 171, 65 situations, 51 taken on the next tick and **zero**
  `Loose` balls at rest within 80 cm outside a restart. The 14 missed
  takes are slow passes the player runs past or balls that come out of
  a contact at high speed, not a ball in the box nobody collects.

The reading of choice A is already in the engine: `choose_off_ball`
(`offball.rs:267-299` and `goes_for_loose_ball`, 406-412) makes whoever reads he
will arrive first go, and `who_takes_the_ball` (`technique.rs:523-534`) uses
`loose_control_radius_cm` for whoever chose `GoToBall` and `ball_reach_cm` for
the others, with no new numbers. The puppet twin is
`the_reader_of_the_race_takes_it_and_the_other_holds` (`state.rs:1982`).
There is no second implementation to do: making players go to a dead
ball would mean playing a ball out of play, a decision different from
DD-22. This diagnosis does not raise `SIM_VERSION`. The wrong guard was the
test `the_match_never_freezes`, which counted the legal stoppage after the
goal as a freeze: it now excludes the dead ball. If the visual defect remains in 2.5D after SIM
171, a new act-by-act cause is needed on that tick, not a tweak of this
reading.
