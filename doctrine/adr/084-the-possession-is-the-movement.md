# ADR-084 — The possession is the movement (OI-128)

- **Status:** Accepted — DD-24, maintainer gave the go-ahead on 2026-11-20
- **Date:** 2026-11-20
- **Decision:** how a player obtains the ball: the same movement, now with the ball
- **Emends:** ADR-082 (DD-22) and ADR-083 (DD-23) in their diagnosis, not in their accepted facts

## LUNA

The maintainer watches the 2.5D (seed 42, tick 233) and corrects the diagnosis: it is
not a matter of "treating the ball as one's own", and it is not enough for the ball to roll.
"Gaining possession of the ball is what players do, each with his own characteristics and abilities. And being an action it is nothing other than itself: instead of making movements without the ball he makes movements with the ball, thus controlling it and trying to keep it at his disposal." *[translated]*

In the engine control sits outside movement. `control_loose_ball` is an
event that assigns `carrier = Some(id)`; `move_agents` moves whoever has no ball
with `OffBallAct`, and whoever has it with `follow_carrier`. Two systems, two natures:
first the player makes movements without the ball, then a different state replaces
his action. That is the puppet: possession arrives at the player instead of being
something he does.

## Real match

A footballer does not stop moving when he takes the ball. He keeps
moving, and the movements he was making in space he now makes with the ball: he
controls it and tries to keep it at his disposal. There is no
"before without the ball" and "after with the ball" as two natures of the player: there is one
movement, which now includes the ball. Whoever gains possession gains it
with his own characteristics — reading, reactivity, technique, speed — not
because a geometric threshold happened to be met.

From the first to the last minute players remain **only players**: what changes is
fatigue and whether they have the ball or not, not who they are as
athletes and as footballers. Their characteristics are not replaced by a
state when the ball arrives: they are always the same ones reading, running and
controlling.

With the LUNA filter: the **finger** is the growing fatigue and the ball coming and
going; LUNA is the stable identity of the athlete, who every minute does the
same things with the same qualities, with or without the ball. Possession is not a
change of nature: it is his own movement, now with the ball.

The maintainer says it again: "we do not want puppets but cognitively evolved players who choose to do the right thing based on their position on the pitch, the arrangement of opponents and team-mates (or not)". *[translated]*
With LUNA: the **finger** is the portion of the pitch, the opponents, the team-mates — the
scene that changes every instant; LUNA is that the choice remains the
player's, who reads it with his qualities. Every act — running, controlling,
passing, threading, shooting — depends always and only on his cognitive,
psychological, physical and technical abilities, read in the scene: never on a rule that
replaces him. The zone is not a table of
behaviours: it is a factor of the scene. If in midfield he covers the space and in
the box he defends the goal, it is not because a boundary imposes the act on him, but because at
that point he sees a different danger, space, team-mate. In the engine there is already
the seed of this: `Place::Keeper { ball_in_area }`, `Threats`, `SpaceValues`, the phase's `asked`.
A tendency per zone, if it is ever needed, must be sought in what the
player perceives in that zone, not assigned as a rule in place of the
reading — and it will be a separate cause, with its own ADR and measure.

## Decision

1. For a loose ball (no incoming pass), control is born
   from the act with which the player moves towards it: if he chose
   `GoToBall` — an act `choose_off_ball` derives from his reading, his
   understanding and his legs — the ball is his within the already declared `loose_control_radius_cm`.
   The movement includes the control; no separate control system is needed.
2. Whoever does not move towards the ball makes off-ball movements and does not take it by
   chance: his reach stays `ball_reach_cm`, from his reactivity. No
   new numbers, no die, no bonus, no script.
3. The puppet twin holds across the whole chain: changing the reading
   (`game_reading`) changes the act and changes who controls the ball; if only
   the act changed without the reading or ability changing, the cause would be rejected.
4. ADR-082 stays valid in choice A (the loose ball is whoever reads he can reach it) and ADR-083 in its fact (the loose ball rolls); their
   diagnosis — "nobody acts to have it", "the ball is frozen" — is superseded
   by this one: the defect is the separation between moving and playing the ball.
5. The zone of the pitch, the opponents and the team-mates stay factors of the scene
   read by the player (`OffBallScene`), not rules that choose in his place:
   no tendency per zone is to be coded as a script.

## Consequences

One cause at a time: `SIM_VERSION` +1, entry in `CHANGELOG-SIM`, golden, P1 and
twin, `fmt`, `clippy`, `cargo test --workspace`, gate `closing`, measure
42..101 and the authoritative table updated. No merge into `main` without
authorisation.
