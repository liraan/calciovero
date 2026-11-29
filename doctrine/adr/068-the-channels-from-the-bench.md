# ADR-068 — The channels from the bench

- **Status:** Accepted (delegated, 2026-11-16) — to be reviewed by the maintainer
- **Date:** 2026-11-16
- **Decision:** DD-10, from decision AP, and the pauses of decisions AM and AO (`context/plans/DECISIONS-2026-11-15.md`; `context/plans/L1-COACH.md`)
- **Supersedes:** ADR-059 §2 (every instruction at the next tick, for everyone)
- **Depends on:** ADR-059, ADR-062 (what a player sees), ADR-013 and decision X (the recommended modules)

*Written in Italian as the project's working language; the decision is binding as written.*

## Context

ADR-059 §2 makes every instruction reach everyone from the next tick. On the pitch it is not like that: from the bench one shouts a word, makes a gesture to someone who is looking, passes a note when play stops. Decision AP wants the channels in L0, as a recommended module: on by default, and switched off it returns to today's immediate arrival. Decisions AM and AO put half-time and water breaks in L0; these are the pauses through which everything passes.

## LUNA

An instruction is not an order to a computer: it has to reach the player, along a road with its own time and its own limits.

## Real match

- **How the actors recognise it:** the coach shouting "higher up!", the full-back turning towards the bench and seeing the gesture, the captain receiving the note during an injury, the team gathered round the coach at the water break.
- **What it depends on:** how much there is to say and when play stops.
- **Who produces it:** the coach choosing the channel, the player looking at the bench, the referee stopping play.

## Decision

1. **Every instruction arrives through a channel** (`Instruction.channel`):
   - **the voice:** a short message, to everyone, from the next tick. No volume and no distance: a maintainer's choice, it would be frustrating.
   - **the gesture:** it arrives when one of his players on the pitch has the bench in his cone of vision (L0 perception), and he passes it on to his team-mates.
   - **the pause:** anything, even a new tactical board, at the first pause after it was given. Pauses are the blow that stops play, half-time, the water break and the substitution, because the man coming on brings the note.
2. **The channel is chosen by the game** if the manager does not choose it, from how much there is to say. Quick instructions, transitions, intention and substitutions go by voice. A board that moves at most two positions goes by voice (a call to one player, a swap of two); one that moves more, or that changes the drawings for third men, goes to the pause. The manager can choose the channel himself.
3. **Water breaks** are a competition rule (`MatchRules.water_breaks`, the minutes). The referee stops play at the first stoppage after each minute, and it is a pause. Each water break adds three minutes to the time, the length of the FIFA cooling break.
4. **The fact of the instruction is narrated when it reaches the team**, not when it is given.
5. **It is a recommended module** (`Match.channels`, on by default). Off, every instruction reaches everyone from the next tick, as before.

## Consequences

- Voice instructions arrive as before: the goldens, including the one with instructions, stay identical.
- **Not yet:**
  - signals prepared during the week that trigger "if, then" plans, and the coach sent off with his assistant: modules of 0.2;
  - in the GUI, the choice of channel and the view of who received the instruction;
  - the psychological effect of team talks, at half-time and in individual calls. It arrives with the psychological states and the traits that read them (L1, decision AM), as written for the maintainer (road A).
- The team-mate who repeats is immediate today: whoever sees the gesture tells everyone by voice, and the voice has no distance.
