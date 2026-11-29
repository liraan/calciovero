# Plan — the match split into plugins (ADR-063)

**Goal:** split `ds-match` into a core and fourteen plugins, with the contract that L1 will also have, without changing football. The maintainer gave the go-ahead on 2026-11-15 (*"let's start"*, *"always autonomously"*).

**Rule for every step:**
- the three goldens identical, bit for bit, on glibc and musl;
- one commit per step, C2 green, E4b bookmark;
- if a step changes even a single result, it is not a split: it becomes a football change, with its own `SIM_VERSION`.

| # | Step | Done when |
|---|---|---|
| 1 | **done (120)** — The order check in the substrate (`MatchState::tick`): do two players moving or contesting in the same tick depend on the order in which they are visited? | a test that swaps the order and finds the same tick record, or the dependency written as an OI with its correction (a `SIM_VERSION`) |
| 2 | **done** — The `ds-match-api` crate: the eight phases of the tick (`Phase`), ADR-012's plugin sheet (`PluginCard`: name, version, what it reads, what it writes, weight, chronicle texts), the `MatchPlugin` contract; without dependencies on the other `ds-*` | the crate compiles, has its own tests, `ds-match` does not use it yet |
| 3 | **sheets done; the per-phase call arrives with step 4** — The registry in the core: `ds-match` lists its plugins (still internal code) with their sheet, and the tick calls them per phase | identical golden; a test that the registry has the eleven mandatory ones |
| 4 | **done** — One plugin at a time, from the most isolated: fatigue, then perception, referee, set pieces, bench, goalkeeper, duels, technical gestures, thinking, body, ball | for each: the module behind the contract, its tests moved, identical golden |
| 5 | **done** — The chronicle outside the engine: `narrative.rs` reads events, does not write into the match | identical golden; `ds-match` no longer depends on the chronicle |
| 6 | **done for psychology; environment and kicks with the sheet only** — The three switchable plugins (psychology, environment, kicks): the sheet declares optional reads, the validator checks them (decision B) | each one switched off, the match runs and the tests prove it |

**Step 1 (2026-11-15):** the only dependency on order found in the substrate was the minimum separation of bodies, corrected in 120. Each player's step is calculated from the snapshot, and off-ball thinking reads what was decided before its turn.

**Step 2 (2026-11-15):** `L0-match/crates/ds-match-api`: `Phase` (the eight phases, in order), `PluginCard` and `Weight` (ADR-012's sheet), `MatchPlugin` (for now only the sheet: the phase methods arrive with the first plugin moved, RULES D3), the names of the eleven mandatory ones and the three optional ones.

**Step 3 (2026-11-15):** `ds-match/src/registry.rs` holds the sheets of the eleven mandatory plugins, read from today's code (the phases, what they read and write, the chronicle texts), with a test that they are the eleven of the contract. The tick will call them per phase when the first plugin is behind the contract: a method enters only with its consumer (RULES D3).

**Step 4, fatigue (2026-11-15):** `ds-match/src/plugins/fatigue.rs`, the first plugin behind the contract: its sheet from the registry, its `run` (reads velocities, writes the bodies' fatigue), called by the tick where `tire_players` used to be; identical golden. The uniform per-phase call (one `MatchPlugin` method per phase) waits for the observable-state type in `ds-match-api`, which is written when two plugins share it.

**Step 4, perception (2026-11-15):** `plugins/perception.rs`: the memory of the last glance (`Memory`), moved out of `state.rs`, with its sheet; the cone and gaze geometry stays in `crate::perception` (public, read by the examples). Identical golden.

**Step 4, referee, set pieces and bench (2026-11-15):** `plugins/referee.rs` (was `rules.rs`; `crate::rules` stays the same module), `plugins/set_pieces.rs` (`apply_restart`, `restart_taker`, `clear_the_spot`, the penalty series), `plugins/bench.rs` (the planned and decided substitutions, the instructions). These are `MatchState` methods in their own files; the `MatchState` fields are `pub(crate)`. Identical golden.

**Step 4, complete (2026-11-15):** the eleven mandatory plugins are modules of `ds-match/src/plugins/`, each with its own type and sheet: ball, body, perception, thinking, technical gestures, duels, goalkeeper, referee, set pieces, bench, fatigue. A test (`every_mandatory_plugin_is_behind_the_contract`) checks that they are the eleven of the contract. `state.rs` went from 4,074 to about 1,585 lines: the core remains (clock, state, events, result) and a `prelude` that the plugins share. The body has its sheet, but movement stays in `spatial.rs`, because it acts on the spatial state. Identical golden.

**Step 5 (2026-11-15):** the chronicle is the `ds-narrative` crate, which depends only on `ds-core`, `ds-model` and `ds-stats`. What remains in `ds-match` is what ties it to the tick record (`NarratedTick`, `narrate_ticks`), and `ds_match::narrate` is the same as before. Identical golden.

**Step 6 (2026-11-15, SIM 121):** psychology switches off with `Match.psychology`: courage no longer holds anyone back and composure leaves pressure as it is. Environment and kicks have their sheet (`registry::OPTIONAL_CARDS`) and not yet code; kicks wait for L1 (OI-110).

**Where the split stands:**
- done: the contract, the eleven mandatory plugins as modules with their sheet, the chronicle outside the engine, one switchable plugin;
- remains, to bring the contract from "declared" to "called": the observable-state type in `ds-match-api` and one `MatchPlugin` method per phase, so that the tick calls the plugins through the registry instead of by name. It is a step that touches every plugin, to be done with an identical golden.

**The contract called (2026-11-15):** `ds-match-api` has `World`, the observable state as a plugin sees it (today: the players, velocity, fatigue, one characteristic by name), and `MatchPlugin::run(phase, world)`. Fatigue is the first plugin that acts only through the contract: the tick calls it in the `Move` phase; a test runs it on a fake pitch of two players, without an engine. Identical golden. `World` grows with the plugin that needs it (RULES D3).

**Perception through the contract (2026-11-15):** memory is the plugin's state (`Perception.memory`, per `PlayerKey`); the plugin reads players, positions and gazes from `World`; the tick calls it in the `Perceive` phase. The engine's world is one for all plugins (`plugins::EngineWorld`). Identical golden.

**The bench through the contract (2026-11-15):** the plugin decides substitutions (planned and from the reacting coach) reading only from `World` (the minute, the carrier, the squads, the roles, the fatigue, the possible velocity, the substitutions already made) and makes them with `World::substitute`; the engine executes them (`MatchState::make_substitution`). The pattern for all: the engine lends the plugin a `StateWorld`, which sees the whole state but only through the contract, removing the plugin from the state for the duration of the call. Identical golden.

**A contract rule (Claude's decision, 2026-11-15):** `run` is for plugins that act in a phase of their own. A plugin that works inside another's step (the goalkeeper in the ball crossing the line, set pieces in the referee's restart, technical gestures in thinking's choices) stays a service, called by that step. How an external plugin calls another's service will be decided by an ADR when external plugins exist (decision 4).

**The contract boundary for L0 (Claude's decision, 2026-11-15, with the LUNA and real-match filters):** what passes through `World` are the plugins that read and write things the contract can state without the engine's types: fatigue, perception, the bench's substitutions (done). Duels, thinking, technical gestures, goalkeeper, referee and ball decide with the engine's types (`DuelContext` and the contact outcome, the perceived scene, the save), which live in `ds-orchestrator`; bringing them into the contract would mean remaking those types in `ds-match-api`, a second model of football to keep aligned with the first. They remain official plugins compiled in (decision 4), each in its own module with its sheet, called by the tick in phase order. Which types an external plugin will see will be decided by the external-plugins ADR, with the first external plugin.

**L0's split is closed:** the contract, the fourteen plugins (eleven mandatory as modules, three optional with the sheet, one already switchable), the chronicle outside the engine, the separation of bodies without order dependency, three plugins called through the contract, the golden identical at every step.
