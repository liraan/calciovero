# Calcio Vero - Deep Simulator · L0 from scratch, and the comparison with today's L0

15 November 2026 · copy in the repo of the document with the same name (https://claude.ai/artifact/BStJk3e2bP2D9FVgnLQakj). If the document changes, realign this file.

## Purpose and boundaries, thought from scratch

L0 is a real match: 22 thinking players, a ball obeying physics, a referee applying the regulations, and at the end a result nobody decided at a desk. This plan is written from football, not from the code: how L0 is made today enters only in the comparison, below. I already knew much of L0 from our sessions, so "from scratch" means from football, not from ignorance of the project.

**The rules of the match are L0.** The foul, the card, offside, stoppage, extra time and penalties are decided inside the match. What remains in L1 are only the rules between one match and the next: how many cautions make a suspension, tie-breaks in the table, promotions.

**Inside L0**

- The match from the kick-off whistle to the final whistle, including extra time and penalties when the competition asks for them.
- The ball, the bodies, what each player sees, what each player decides, the technical gestures, the duels, the goalkeeper.
- The referee and the regulations: fouls, advantage, cards, offside, ball out of play, restarts, stoppage.
- The bench: instructions, substitutions, changes of formation (ADR-059).
- The state that changes during the match: fatigue, and who has taken a knock.
- The chronicle, the statistics and the why of every event, derived from the facts.
- Saving and identical replay.

**Outside L0:** what happens between two matches (L1) and what builds a team over time (L2).

**L0 is finished when:** a match is played, saved, reloaded and replayed identically on every platform; every event has its readable cause; average statistics stay within the distances of real football without any number having been retouched to get there; the match lasts short enough to let a day of L1 run in the background.

## The structure: a core and the plugins

As in L1: a core that knows no football and plugins that do, each with ADR-012's sheet.

- **The match core** holds the tick clock, the observable state of the pitch (where the bodies and the ball are, who touches it), the plugin registry, the events and the record for replay.
- **Every tick has seven fixed phases,** always in the same order: perceive, decide, act, move (physics), resolve contacts, referee, record. Each plugin hooks only into its own phases.
- **Within a phase the 22 players are handled in a fixed order,** and nobody sees the choices of the others made in the same tick: all decide on the world of the previous tick. Thus order does not change the result and the phase can also be parallelised.
- **Eleven plugins are mandatory,** because without them there is no football match. **Three can be switched off** (in-match psychology, environment, in-match knocks): without them the match is poorer but still true (ADR-013 §8).
- **Whoever watches does not touch.** The chronicle, statistics and GUI read events and state, never write into the match.

> Diagram (in the doc): the tick's seven phases in a row, and under each the plugins that hook into it.

Each plugin hooks only into its own phases; the goalkeeper is the only one crossing three, because he is a complete actor.

## The common contracts

Eight rules apply to every match plugin.

| Rule | What it means |
| --- | --- |
| Time is the tick | A step of fixed duration; everything that happens, happens in a tick and in a phase |
| The match is a function | Seed, teams, configuration and instructions with their tick always give the same record, on every platform |
| No dice | A gesture's outcome comes from characteristics, situation and physics, never from a draw |
| Every player thinks | Each of the 22 sees, recognises his possibilities and chooses; the team's intention is something he reads, not a weight on choices |
| Three data planes | True characteristics are hidden behind a door; the pitch state is observable; what the manager sees are estimates |
| Every event has its cause | Type and fields suffice to say why it happened, without special traces |
| Statistics are derived | No number is retouched to get closer to real football: a distance is a question about causes |
| Every number has a source | Every parameter cites where it comes from, or says it is arbitrary |

**The record** is the match's product: the events with their causes, the positions tick by tick and the instructions received. On its own it suffices for replay, chronicle, statistics and analysis.

## The plugins, one by one

Fourteen plugins: eleven mandatory, three switchable. Outside the match, as observers, are the chronicle and statistics.

| Plugin | Tick phases | Mandatory | One sentence |
| --- | --- | --- | --- |
| Ball | move | yes | Flight, bounce, roll, spin, posts |
| Body | act, move | yes | Accelerating, braking, turning, balance |
| Perception | perceive | yes | What each sees, where he looks, what he remembers |
| Thinking | decide | yes | Recognising possibilities and choosing, with and without the ball |
| Technical gestures | act | yes | Pass, shot, cross, control, dribble, header, clearance |
| Duels | resolve contacts | yes | Tackle, protection, aerial duel, the contact that becomes a foul |
| Goalkeeper | perceive, decide, act | yes | Positioning, saving, coming out, distributing |
| Referee | referee | yes | Fouls, advantage, cards, offside, stoppage, extra time and penalties |
| Set pieces | decide, act | yes | Kick-off, throw-ins, corners, free kicks, penalties, wall |
| Bench | decide | yes | Instructions, substitutions, formation (ADR-059) |
| Fatigue | move | yes | Energy falling and returning over the 90 minutes |
| Psychology | decide | no | Clear-headedness under pressure, courage, nerves |
| Environment | move | no | Rain, wind, heavy pitch |
| Knocks | resolve contacts | no | The contact that hurts and who must leave |

### Ball

- **Reads:** the gesture that struck it (where, with what surface, with what force), the pitch.
- **Writes:** position, velocity, ball spin at every tick.
- **Functions:** aerial trajectory with drag and spin, bounce, rolling with friction, posts and crossbar, the line crossed (goal, goal kick, touchline); saying in advance where the ball will be, with the same formula that then moves it.

### Body

- **Reads:** the movement intention, physical characteristics, fatigue.
- **Writes:** position, velocity, body orientation, balance.
- **Functions:** acceleration and top speed, costly changes of direction, turning, the body and the gaze not necessarily pointing at the same place, the distance at which he arrives on the ball.

### Perception

- **Reads:** the pitch state, where each one looks.
- **Writes:** each player's scene (teammates, opponents, ball, spaces), with what he remembers of what he no longer sees.
- **Functions:** visual field, occlusion, looking around as a behaviour, ageing memory.

### Thinking

- **Reads:** his own scene, the team's intention, his own characteristics, the ball's state.
- **Writes:** the chosen action and the moment to start it.
- **Functions:** with the ball, recognising possible passes, shots, carries and dribbles and choosing one; without the ball, the ball's primary objective, making oneself available, covering, pressing, holding the position; the time of each choice.

### Technical gestures

- **Reads:** the chosen action, the body, the pressure on him, technical characteristics.
- **Writes:** the contact with the ball (point, surface, force, direction) and how far it deviates from what was intended.
- **Functions:** short and long pass, shot, cross, control and reception where the ball arrives, touch carries, dribbling, header, clearance, the involuntary deflection.

### Duels

- **Reads:** nearby bodies, who wants the ball, physical and character characteristics.
- **Writes:** who comes away with the ball, the contact, the foul contact.
- **Functions:** standing and sliding tackle, protecting the ball, shoulder charge, aerial duel; the contact that stays legal and the one that becomes a foul, without dice.

### Goalkeeper

- **Reads:** his own scene, the incoming shot or cross.
- **Writes:** positioning, dive, catch, parry, exit, distribution.
- **Functions:** positioning by reading the action, the save as a meeting of trajectory and body, coming out on crosses and in depth, distributing with hands and feet.

### Referee

- **Reads:** contacts, positions at the moment of the pass, the ball, time lost.
- **Writes:** whistle, restart, card, stoppage, end of the period.
- **Functions:** judging the foul, advantage, caution and send-off, offside, ball out, stoppage from time lost, extra time and penalties when the competition asks for them.

### Set pieces

- **Reads:** the restart decided by the referee, the bench's instructions.
- **Writes:** where players stand, who takes the kick, the wall.
- **Functions:** kick-off, throw-in, goal kick, corner, direct and indirect free kick, penalty, the penalty series.

### Bench

- **Reads:** instructions with their tick, fatigue, cards, score.
- **Writes:** the team's intention, substitutions, the new formation.
- **Functions:** team and individual instructions from the manager; the other coach's choices without dice; substitutions, with their rules (how many, when).

### Fatigue

- **Reads:** how much each one runs and sprints, physical characteristics.
- **Writes:** the energy available now.
- **Functions:** energy falling with efforts and returning during pauses; fatigue slowing and worsening gestures.

### Psychology, switchable

- **Functions:** clear-headedness under pressure, courage in challenges, nerves after a mistake or an injustice; all as a state changing with the match's facts.

### Environment, switchable

- **Functions:** rain and heavy pitch on rolling, wind on the ball's flight.

### Knocks, switchable

- **Functions:** the contact that hurts, measured from its force, and the player who must leave; hands L1 the start of the injury.

## Tests and order of work

**The proofs that close L0:** the golden of a match on several platforms; twin tests for every characteristic (two players identical except one, the same scene); repeatable scenarios (a cross, a penalty, an offside); the comparison with real football on at least 60 seeds; a match's duration measured at every change.

**The order, from the most physical to the most human,** because each step rests on the previous:

1. The core: tick, phases, record, replay, determinism on several platforms.
2. Ball and body: physics, before people.
3. Technical gestures and reception: contact with the ball.
4. Perception: what each one sees.
5. Thinking: with and without the ball, with the team's intention.
6. Duels and goalkeeper.
7. Referee and set pieces: the match becomes regulated.
8. Bench and fatigue: substitutions and instructions.
9. Derived realism: distances from real football read as causes.
10. The three switchable plugins.

## The comparison with today's L0

Almost all of L0's football is there: of the fourteen ideal plugins, five are done, seven partly done, two missing, and even the core is half. The big difference is the form: L0 has no plugins, it is a single engine. Read on `main` (`e02c08b`, `SIM_VERSION` 112, 15 November).

| Ideal plugin | Where it is today | State | What is missing |
| --- | --- | --- | --- |
| Core | `ds-match` (tick, state, record, save), `ds-stats` (event chain) | partly | No plugin registry or sheet; golden verified only on Linux, not yet on Windows and macOS (OI-99) |
| Ball | `ds-match/spatial.rs` | partly | Flight with air drag, bounce, posts; no spin (no trace of spin) |
| Body | `ds-match`, ADR-031 and ADR-033 | done | The body relative to the ball is not yet fully read (OI-64) |
| Perception | `ds-match/perception.rs`, ADR-034 | partly | Players see exact positions: the largest open cause; ADR-062 fixes the form, the magnitude awaits a source |
| Thinking | `ds-orchestrator`, ADR-043, 047, 052, 056 | done | The team's intention is half: ADR-059 at steps 1 and 2, quick instructions and transitions at step 3 |
| Technical gestures | `ds-orchestrator`, `ds-calculator`, ADR-037, 048, 053, 054, 058 | done | Too accurate: completed passes 94.5% against 83% (OI-100) |
| Duels | ADR-042, `balance/duel.json` | done | `duel.json` values are largely without a source; the carrier protects almost always (OI-103); the second man on high balls is missing (OI-102) |
| Goalkeeper | ADR-045, ADR-046 | partly | Positioning by reading the shot, coming out as a choice (step 10d) |
| Referee | `ds-match/rules.rs`, ADR-021, 026 | partly | Offside, fouls, cards, advantage, penalties, stoppage and the clear scoring chance are there; extra time and final penalties are only a field in the model, not played; `strictness` must be removed (OI-55) |
| Set pieces | `ds-match`, step 74 | partly | Restarts with the Laws' distances; wall and penalty series missing |
| Bench | `ds-model/squad.rs`, ADR-059 | partly | Substitutions planned before the whistle and made at the first stoppage; no coach reacting to the match; instructions at step 3 |
| Fatigue | ADR-030, step 73 | done | Declining concentration, second clouding factor (OI-70) |
| Psychology | — | missing | Clear-headedness, courage and aggressiveness are in the plan (step 10), not yet in the code |
| Environment | `ds-model/pitch.rs` | partly | Weather exists in the model; its weight on the ball is to be verified |
| Knocks | — | missing | The `Injury` event exists but nobody produces it |

**The structural differences,** more important than the cells:

- **No plugin system.** `ds-match` has seven reasons to change (tick, movement, perception, events, Laws, save, chronicle): ADR-041 declares it and defers the split (OI-94). ADR-012's `MatchPlugin` trait was never defined.
- **The tick's phases are not a written contract.** Who decides and when is established by the orchestrator, with its time per choice (ADR-056). I have not verified whether all decide on the tick's world first, as the ideal plan asks.
- **Whoever watches is inside the engine.** The chronicle (`narrative.rs`) lives in `ds-match`; `ds-core`'s event bus has no consumers (OI-40).
- **Documents age relative to the code** (OI-31, OI-49).

## What is worth doing

Do not rewrite L0: the football it contains is already that of the ideal plan, and the open distances have known causes. It is worth adding the missing pieces, then giving it plugin form before L1.

1. **Before closing L0, the football pieces L1 will use immediately.**
   - Extra time and the penalty series: L1's cup cannot be played without them.
   - An opposing coach reacting during the match (substitutions and instructions), not only planned substitutions.
   - The wall on free kicks.
   - The knock that takes a player off, to hand to L1's injuries.
2. **Perception with error (ADR-062) remains the first cause to close.** It explains together the perfectly read offside line, balls that do not go out and part of the excessive accuracy.
3. **Clear-headedness, courage and aggressiveness,** already in step 10: they are the ideal plan's "psychology" plugin.
4. **With L0 closed, an ADR splitting `ds-match` into plugins** (OI-94), with the same contract as the season: a public `ds-match-api` crate like `ds-season-api`, the sheet, the tick's phases written down. It must be done before L1's step 1, because the two contracts resemble each other and contributors learn once. The golden must stay the same: it is a split, not a football change.
5. **The cleanups already listed:** remove `strictness` (OI-55), use or remove the event bus (OI-40), bring the chronicle out of the engine, realign the documents (OI-31, OI-49).
6. **The golden on Windows and macOS** (OI-99): the maintainer's PC is Windows, so the first check can be done by Claude Code there, in a few minutes.
