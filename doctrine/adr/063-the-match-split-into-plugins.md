# ADR-063 — The match split into plugins

- **Status:** accepted (maintainer, 2026-11-15: *"let's begin"*, *"always autonomously"*), to implement one plugin at a time with identical goldens
- **Date:** 2026-11-15
- **Closes:** OI-94
- **Amends:** ADR-041 (the split of `ds-match`, deferred), ADR-012 (the plugin card)
- **Depends on:** decision A and decision 4 of `plans/DECISIONS-2026-11-15.md`, ADR-035, ADR-052, ADR-059

*Written in Italian as it was proposed; the decision is binding as written.*

## Context

`ds-match` has several reasons to change (OI-94): the tick, movement, perception, off-ball thinking, the Laws, events, saving, the narrative. On 15 November 2026 the maintainer decided not to rewrite L0: first the football is finished, then it is split into plugins with the same contract L1 will have (`ds-season-api`), so that a contributor learns only one model.

## Decision

1. **The core of the match** does only five things:
   - the tick clock, 10 per second;
   - the observable state of the pitch (positions, velocities, the ball, possession, the score, the periods);
   - the plugin registry, with the card from ADR-012: name, version, what it reads, what it writes, weight in the level of detail, narrative texts;
   - the events (Plane B, append-only);
   - the record and the replay.
2. **The tick phases are a contract**, eight and in this order (decision A of 15 November):
    1. perceive (the cone, the gaze, the memory);
    2. decide off the ball;
    3. decide on the ball (the carrier sees the moves just decided);
    4. act;
    5. move;
    6. resolve contacts;
    7. referee;
    8. record.
   Each plugin declares which phase it writes in. In the same phase nobody reads what another writes in that phase.
3. **A public crate `ds-match-api`**, twin of L1's future `ds-season-api`: the plugin contract, the types of the observable state and of the events, the phases. Without dependencies on the other `ds-*`, like `ds-testkit`.
4. **Eleven mandatory plugins:** ball, body, perception, thinking, technical gestures, duels, goalkeeper, referee, set pieces, bench, fatigue. **Three can be switched off:** in-match psychology, environment, knocks. Optional reads are declared in the card and checked by the validator (decision B).
5. **Officials compiled in, externals in WebAssembly** (decision 4): isolated, deterministic, canonicalised NaNs, with fuel; one contract only.
6. **The split does not change the football:** at every step the three goldens stay identical, bit for bit, on glibc and musl.

## Verification in today's code (SIM 118): does everyone decide on the previous tick's world?

Not entirely:
- **Off the ball** (`state.rs` `decide_off_ball`): every player reads positions, memory and the team's view (`TeamView`) computed before the loop over the players. He writes his own act for himself, and no teammate reads it in the same loop. Here the order does not matter.
- **The carrier** reads the acts just decided off the ball. That is intended (decision A, phase 3 after phase 2), and the contract declares it.
- **The substrate in `MatchState::tick`** (movement, ball, challenges, covering) loops player by player. I have not verified whether two players moving in the same tick depend on the order (the minimum separation, the challenge). This is the first thing to check before parallelising: if they do, phases 5 and 6 must be done in two passes, first computing everything from the previous world and then writing.

## Table: module, reason for change, future plugin (from today's code)

| Today's module | Reason for change | Future plugin |
|---|---|---|
| `simulate.rs`, `driver.rs` | the clock, the periods, extra time and penalties | core (clock), set pieces (the shootout) |
| `spatial.rs` (positions, flight, bounce, interception) | the physics of the ball and of the bodies | ball; body |
| `perception.rs`, `MatchState::remember` | the cone, the gaze, the memory | perception |
| `state.rs` `decide_off_ball`, `ds-orchestrator/offball.rs` | off-ball thinking | thinking |
| `state.rs` carrier's choice, `ds-orchestrator/read.rs` | thinking on the ball | thinking |
| `ds-orchestrator/lib.rs` `resolve_*`, `ds-calculator/kick.rs` | pass, shot, control | technical gestures |
| `ds-calculator/duel.rs`, `state.rs` `challenge_carrier` | the challenges | duels |
| `ds-calculator/save.rs`, the goalkeeper in `state.rs` | saves, coming off his line, the ball in hand | goalkeeper |
| `rules.rs`, fouls and cards in `state.rs` | the Laws | referee |
| `state.rs` `apply_restart`, `clear_the_spot`, `restart_taker` | throw-ins, free kicks, corners, penalties | set pieces |
| `state.rs` `substitute_due`, `tired_for_fresh`, `instruct_due` | substitutions and instructions | bench |
| `ds-calculator/fatigue.rs`, `tire_players` | fatigue | fatigue |
| (not yet) composure, courage | the modulators of the moment | in-match psychology (can be switched off) |
| (not yet) pitch, weather | the surface, the wind | environment (can be switched off) |
| (not yet) `Injury` | the knock that forces a player off | knocks (can be switched off) |
| `fact.rs`, `ds-stats` | the events | core (events) |
| `save.rs`, `record.rs` | saving, replay, tick record | core (record and replay) |
| `narrative.rs` | the narrative: the observer does not write into the match | outside the engine (an events reader) |

## Consequences

- Every plugin has its own tests and its own twin; the golden is the core's test.
- The cost is a long split, one step per plugin, each with an identical golden.
- The first step is checking the order in the substrate (above): if the order matters, it must be made order-independent before splitting, and that step changes the football, so it carries its own `SIM_VERSION`.
