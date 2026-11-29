# Code audit — Calcio Vero (2026-11-23, HEAD 1f5da3e)

**What this is.** The correction plan born from the code audit requested by the maintainer on 2026-11-23 ("analyse all the code looking for inconsistencies and redundancies"; "one of the preconceptions is one crate per responsibility"). Mandate: start from point 1 and continue autonomously until all problems are resolved. Each closed entry reports here the commit that closes it.

Read-only analysis of ~44,000 lines of Rust (15 crates) by 8 parallel analysts (space, engine, rules, orchestrator, data, tools, tests/docs, crate boundaries). About 160 raw findings, merged here and without duplicates. ✔ = verified by hand by me on the code; the others are verified by the analyst reading the lines.

## A. Defects that change the match (bugs)

**Status (2026-11-23):** A1-A7 and A9-A19 closed in SIM 196 (DD-55). A8 moved to B (it is the actor's choice, together with the set-aside `sim-189-first-time` branch). The GUI test of the offside lines revealed one more defect: the lines were reconstructed from the last pass *received*; now the call states the tick in which the ball was played (`played_tick`).

| # | Finding | Where | Verification |
|---|---|---|---|
| A1 | `ball_at_line`: with the ball towards x=0 `dx` is negative and `.max(1)` turns it into 1 → y/z at the crossing extrapolated with the wrong sign. Gets the deflected save onto the post and the "header on target" towards the home goal wrong | spatial.rs:1287-1290; used by keeper.rs:122, technique.rs:162 | ✔ |
| A2 | The goalkeeper who must save is identified with fixed ids (slot 0 / 100): after a substitution or a goalkeeper's send-off `keeper_meets_the_shot` finds nobody → every shot on target is a goal | plugins/ball.rs:170-173 (also `players.first()` in duels/referee/set_pieces/technique) | ✔ |
| A3 | Offside never called on a ball won in the air (headed cross): `offside_at_pass` is emptied without a check | technique.rs:387-389 (the check exists only at 1065) | ✔ |
| A4 | Restart blocked: the taker's substitute is chosen with `spatial.iter()`, which includes sent-off/removed players (in `off_pitch` at (half, -300)); if he is the closest the restart never starts | set_pieces.rs:169-183, spatial.rs:2284 | ✔ |
| A5 | Penalties and kick-off after substitutions: `on_pitch_count`, `shootout_order` and `kick_off` read the initial squad (`ctx.match_`), not the live one: after 3 substitutions possible shooters drop to 8, substitutes do not kick | simulate.rs:135,154,200-206; set_pieces.rs:248,414,437 | ✔ (reading) |
| A6 | Substitutions during the penalty series (Law 10 forbids it) and the taker replaceable after the order is fixed | set_pieces.rs:36/467 + simulate.rs:97 | plausible |
| A7 | Planned substitutions ignore `subs_allowed` (only ordered ones have `take(left)`); and the limit exists twice (`MAX_SUBSTITUTIONS=5` and `MatchRules.subs_allowed`) | bench.rs:52-60 vs 63-72; squad.rs:412 | ✔ |
| A8 | ✅ SIM 197: `first_time` uses `own_scene`, the same head as `decide`. Before: `Actor::first_time` evaluated "control" with a perfect shooter, fixed right foot, empty `first_touch` (always controls) → one-touch play was undervalued | actor.rs:206-207 | analyst |
| A9 | `tick_steps` declares the ball stopped at the first bounce of a nearly vertical ball: predictions (`intercept`, `drop_point`) stop there, real physics continues | spatial.rs:322-336 | analyst |
| A10 | Goal: two line-crossing rules (ball centre for a shot, whole ball for the rest) | ball.rs:112-114 vs 234-236 | analyst |
| A11 | Advantage + knock: the comment says "the man on the ground stops play", the code counts the pause and lets play continue | referee.rs:559-607 | analyst |
| A12 | `play_advantage(…, half_length)` receives the full length; the test passes half length → the test guards another threshold | referee.rs:346, 605, 719 | analyst |
| A13 | `shootout_kick_event_done`: an event without an actor (Instruction, WaterBreak) closes the penalty as missed | referee.rs:390-400 | plausible |
| A14 | The clearance chooses the foot from the pitch's absolute side (the bug already fixed for the pass in SIM 55) | orchestrator lib.rs:848-852 vs 667-673 | analyst |
| A15 | Body separation per axes (push at 45°, √2 too strong; two bodies on the same point never separated) | spatial.rs:2324-2328 | analyst |
| A16 | `kicker_nerves` ignores the psychology switch: estimate ≠ execution with psychology off | orchestrator lib.rs:1021 vs 376; technique.rs:236 | analyst |
| A17 | The narrator looks for the `goal` field on the shot, which does not exist (there is `on_target`): "shoots wide" never appears | ds-narrative lib.rs:232 | ✔ |
| A18 | `EventChain::verify` recomputes nothing: it compares saved `current` with the saved hash → a tampered save passes; the `hashes` field is never read | ds-stats chain.rs:87-95 | ✔ |
| A19 | `is_home` in ds-demo ignores substitutes (and `ball.rs:282` for the own goal has the same pattern: to verify) | friendly.rs:243 | analyst |

## B. One crate per responsibility (the principle is respected only in the dependency graph)

Graph: no cycles, tools do not depend on orchestrator/db/calculator. But inside:

| # | Violation | Where |
|---|---|---|
| B1 | ✅ **Closed (ADR-112, DD-56)**: `latents_for` private, the engine asks the actor for readings, a plugin reads only what its sheet declares, structural test. Before: **Plane A leaves the vault**: `pub fn latents_for` returned all latents ("Read-only access for match plugins"), `World::characteristic` opened them to the plugin contract; the engine read them in technique.rs:236, thought.rs:234/383-387/889, set_pieces.rs:520, referee.rs:563, fatigue.rs:40. Against ADR-003, ADR-041 §3, the orchestrator doc ("never exposes a latent value") and context.rs:35 | ✔ |
| B2 | 🟡 **Partly (2026-11-24)**: choosing the place with the ball (`choose_place`) passes to the actor, `ds_orchestrator::offball::choose_offer_place` from an `OfferPlaceScene` built by the engine, with its own reading of the line (`GroundTruth::choose_offer_place`); as already `choose_closed_place`. Identical goldens. Also (2026-11-24): the goalkeeper's exit (`GroundTruth::keeper_comes_for`), courage on the high ball (`goes_up_against`, formula in `ds_calculator::duel::goes_up`), the goalkeeper's depth (`keeper_line_depth_cm`), the header shot (`choose_header_shot`), the reading of the game put into the scene by the actor himself (`Actor::decide`); `courage`, `foresight` and `risk_appetite`, which returned raw characteristics, are private (follow-up to ADR-112). Remain: the coach's substitutions in `bench.rs`, `decide` in `thought.rs` as the conductor of calls. Before: **The engine decides**: `MatchState::decide` is in ds-match (thought.rs) and calls `resolve_pass/duel/shot`; choices made in the engine (best foot, goalkeeper exit with threshold 0.5, place to close, coach substitutions in bench.rs). ADR-041 §4 says MatchState does not call `resolve_*`; the anti_leak test looks only for `.resolve_choice(` | analyst |
| B3 | 🟡 **Partly (2026-11-23)**: in `ds-calculator` the interval of scans (`latency::scan_interval_ticks`), the horizon (`ThoughtBalance::horizon_cm`), the taker's quality (`kick::set_piece_quality`, also used by the test that copied it), the shot's force (ADR-112), the pass weight (D). Remains: duel formulas composed in the orchestrator, `CoachBalance::minute` (goes with B2). Before: **Formulas outside the calculator**: the orchestrator calls `latents_for` 38 times and writes its own formulas and weights (duel, taker, scanning); formulas also in ds-match/balance.rs (`KnockBalance::knocks`, `CoachBalance::minute`, `stoppage_for`) and in set_pieces (the wall) | analyst |
| B4 | 🟡 **SIM 198**: the shot's flight time (engine) and of imagined shots (calculator) with air, like the lofted pass. What remains: the three implementations live in three crates (a single flight function in `ds-calculator` would be the next step). Before: **Ball physics in three crates with different models**: engine (with air), orchestrator (shot without air, throw with air), calculator (chip at constant speed "the same physics") → the actor imagines a different flight from the one the engine executes | analyst |
| B5 | ✅ **Closed (2026-11-23)**: `MatchResult` without chronicle, `ds-match` without `ds-narrative` (only as dev-dependency of field tests), `narrate_ticks` in `ds_demo::narration`, tools read the chronicle from events; `SCHEMA_VERSION` 4. Before: **The engine depends on the chronicle** (ds-match → ds-narrative, `NarrativeEntry` inside `MatchResult`), against STRUCTURE.md and ADR-063 | ✔ (Cargo) |
| B6 | ✅ **Closed (2026-11-23)**: `why_conceded` and its helpers in `ds_narrative::why`; ds-demo re-exports it. Before: **Chronicle written outside ds-narrative**: `why_conceded` in ds-demo, used by the GUI | analyst |
| B7 | 🟡 **Declared**: STRUCTURE says ds-stats holds the events and statistics belong to the engine and the readers. Remains to verify that the definitions coincide. Before: **Statistics outside ds-stats**: `MatchStatistics` in ds-match, ds-reference recounts shots/shots on target with another definition | analyst |
| B8 | **Balance loaded in two crates**: ds-match/balance.rs loads 12 JSONs; `ball.json` is deserialized twice with different types (i16 vs f64) | analyst |
| B9 | 🟡 **Declared (2026-11-23)**: `ds_match_api::phase` states the order the core executes today next to the contract's; following the phases changes the match and waits for an ADR. Before: **Plugins in name only**: 3 of 11 plugins implement `run()`; the phase order declared in ds-match-api (`Phase::ALL`) is not the one executed; the sheets do not declare the real readings (fatigue reads endurance; referee injury_proneness; "knocks: no code yet" though it exists) | analyst |
| B10 | 🟡 **Declared**: STRUCTURE says ds-demo is also the library of views. Before: ds-gui depends on ds-demo (a tool on another tool): ds-demo is also a shared library | analyst |

Crate table (from the analyst): respect their responsibility ds-core, ds-model, ds-fixtures, ds-testkit, ds-test-runner, ds-gui (almost); **partial** ds-stats, ds-calculator, ds-orchestrator, ds-match-api, ds-narrative, ds-demo, ds-reference; **no** ds-db (open vault) and ds-match (decide, reads plane A, depends on the chronicle, loads balance and formulas).

## C. Data and balance: same numbers in several places, numbers without a source

**Status (2026-11-23):** C1 closed: Law 1 has a single source (`laws.json` → `ds_calculator::laws`); duplicates removed in obstacles.json, thought.json, offball.json and the 366/244/732/3400 in the code; identical golden. **C2 closed** with distinct names, without changing the match: `choice_pressure_radius_cm` (300, how pressed the deciding player feels) and `pressure_radius_cm` (500, the Pressure event and reception); `watch_mark_radius_cm` (800, the marker watches his man) and `mark_radius_cm` (300, who makes himself available). Unifying them at 5 m was tried (SIM 197, not committed): it broke two behaviour guards (the wider team on request, the ball forward in dribbling); both values are without a source, they remain distinct until calibration. **C6 closed**: `TICKS_PER_SECOND` constant, the engine rejects another value, tools read it; `MatchConfig.duration_minutes` removed (never read). **Also closed:** C3 partly (removed `reading_weight`, `risk_weight`, `clear_salience` and `ChoiceCandidate.risk`, never read; the six offball.json keys reachable only in tests remain, they go with B2), C4 (the four missing rows; SOURCES count redone: 214 parameters, 0 without a row), C7 (the custodian reads `max_speed` and `maximal_force`; `Acceleration` remains without a root and says so), C8 (the balances of thinking, off-ball, shot, block and kick read once: integration suite 255 → 146 s). **C5 partly:** 915 and 550 from Law 1 (`laws.json`), the goalkeeper off his line (`keeper.json` `line_offset_cm`), the base and step of understanding (`offball.json`), the turf of `TeamView` from ball physics; identical goldens. **C5, SIM 199:** each player's head for the high ball. **C5, also:** `taker_radius_cm` in offball.json. **Open in C5:** `TAKER_RADIUS_CM`, the `0.8` of `read.rs`, the prediction horizons of `spatial.rs`.

| # | Finding |
|---|---|
| C1 | Goal and area in 3 JSONs and 4 points of the code: `goal_half_width_cm` in laws.json **and** obstacles.json (read by different modules), `goal_width_cm` in thought.json, `366`/`244` written in orchestrator lib.rs:490, `GOAL_WIDTH_CM` in read.rs:285, `(…, 3400, 244)` in thought.rs:93/1144 and technique.rs:707 (fixed goal centre: wrong on a pitch not 68 m wide); `keeper_box_*` (offball.json) duplicates `penalty_area_*` (laws.json), `is_cross` and technique rewrite the predicate |
| C2 | Same key, different values: `pressure_radius_cm` 500 (influence.json) and 300 (shot_choice.json); `mark_radius_cm` 800 (scanning) and 300 (offball) |
| C3 | Keys loaded and never used (weights per option that ADR-052 says were removed): `reading_weight`, `risk_weight`, `clear_salience` (silenced with `let _`), and in offball.json six keys (`hold_salience`, `challenge_salience`, `mark_salience`, …) reachable only in tests; `ChoiceCandidate.risk` written 7 times and never read |
| C4 | Keys without a row in SOURCES.md: `intesa_yield_milli`, `water_break`, `same_line_cm`, `line_break_milli` (the "0 undocumented" is false); SOURCES rows describing removed keys; status "sourced" on values declared arbitrary |
| C5 | Numbers in the code without a key or source: `HEAD_HEIGHT_CM=180` (instead of the player's height), `GK_LINE_OFFSET_CM=200`, 915/550 from Law 1 (laws.json has them but "only the GUI reads them"), `TAKER_RADIUS_CM`, understanding 0.5/0.1/0.6, `ground_keep 0.957`, `0.8` in read.rs:799, strong-foot default [0.5, 0.15], `kick.speed(0.85,…)` copy of `power_strong` |
| C6 | **10 ticks per second taken for granted** everywhere (`ticks_per_second` configurable but physics, KICK_TICKS, scan, GUI, ds-demo `×600`, test channels.rs `tps=10`); `duration_minutes`, `half_time_minute` and `Match.seed` never read |
| C7 | The custodian returns 0.0 for `MaxSpeed` and `MaximalForce` even if the latents exist |
| C8 | ThoughtBalance (and others) re-parsed from JSON in 16 hot spots (`perceived` for every pair of players, every tick), while other balances are cached |

## D. Duplicated logic (redundancies)

**Status (2026-11-23), first pass, identical goldens:** `contact`/`drag` computed once in `resolve_shot`; `stoppage_for` uses `StoppageTime::total`; `goal_side_of` uses `step_towards`; `flip_possession` uses `other`; the double block of `tick()` is `move_bodies` + `count_possession`; `visible_to` uses `in_cone`; ds-demo has one `hex` and one `importance_kind`; the board formats stoppage with the period's duration (before `> 45`, wrong at 45' and in extra time).

**Second pass, identical goldens:** the imagined ground-pass speed is `KickBalance::weighed_pass_speed` (was in four places, also in offball), rolling ticks `KickBalance::rolling_ticks` (two), the chip's arrival `lob_landing` (two). **Third pass, identical goldens:** `MatchSave` no longer writes the chain twice (verifies the result's, SCHEMA 5); `apply_restart` and `call_restart` share `stop_for_restart`; the three determinism tests of `engine.rs` are one. **Open:** the formulas that already diverge from each other (see below: "he gets there in time", pressure on the kick, `choose_place`/`choose_closed_place`, the two `World`s): merging them changes the match and goes with section B.

Visual cone written 3 times (perception.rs); `kick_pressure` and `difficulty` with the same calculation at two different points; shot formula copying `ThoughtBalance::expected` without the clamp; imagined ball physics copied in 4-5 points of read.rs/offball.rs/lib.rs; "he gets there in time" with three formulas (with and without reaction time); `choose_closed_place` (orchestrator) and `choose_place` (engine) nearly identical and already diverging; two implementations of `World` (EngineWorld/StateWorld) with different behaviours on fatigue and ids; duplicated block in `tick()`; `apply_restart`/`call_restart` and `header_at_goal`/`header_at_goal_aimed` copied; `contact`/`drag` computed twice in `resolve_shot`; attacking side derived in 4 ways; three conventions for the "bench"; `MatchSave` serializes events twice; duplicated helpers in tools (hex, importance, formatted stoppage with an off-by-one between board and friendly).

## E. Tests that cannot fail

**Status (2026-11-23):** closed. E1: the four determinism tests do the second run with the real engine (`::ds_match::…`), not with the cache. E2: the repertoire has detectors for "turn" and "stop" (done from SIM 86 and 78); acts without a detector are a list for the reader, not an impossible assertion. E3: anti_leak also reads plugins/mod.rs, psychology.rs, simulate.rs, driver.rs, engine.rs. E4: ds-test-runner really replays the save, the chain is recomputed, no xG named and unread, a panic becomes a failed scenario (with its test). E5: removed `2+2==4` and the four `version_is_not_empty`; "minute ≤ 120" and "possession sums to 1" replaced by "the clock does not go backwards" and "both teams have the ball"; removed the exhaustive match of viewmodel and that of `ShotType`. In addition: `channels.rs` read the tick from the minute with the wrong convention, now from the tick register.

| # | Finding |
|---|---|
| E1 | **The suite cache makes determinism tests trivial**: `the_same_instructions_give_the_same_match`, `recording_does_not_change_the_match`, `the_same_seed_gives_the_same_frames`, the kick's "no die" compare a result with its copy in cache (✔). The comment in support/mod.rs says the opposite. True determinism is still checked by the goldens and the tests in engine.rs |
| E2 | `repertoire`: the `NOT_YET` check cannot fail (acts are never inserted) and its reasons contradict ACTIONS.md (Turn, Stop, Cover, Shield done) |
| E3 | anti_leak does not read psychology.rs, mod.rs, simulate.rs, driver.rs, engine.rs; looks only for `.resolve_choice(` |
| E4 | ds-test-runner: `SaveLoadScenario` does no replay, "every event has a cause" checks only the minute, "xG ≥ 0" does not read xG, panics are not caught |
| E5 | Always-true assertions (`2+2==4`, minute ≤ 120 after a clamp, exhaustive matches, possession `1 - home`) |

## F. Documentation that does not tell the truth (summary)

**Status (2026-11-23):** done: test count (607, plus one ignored), `rules.rs` → `plugins/referee.rs` in CONTRIBUTING, ACTIONS and L0-match/README, ACTIONS' header and §4.1 (ADR-042 accepted), ADR-002 superseded in the table, plugins and balance described as they are (modules with a sheet; `.json`), _index without non-existent crates and with the four that were missing, the `pcfm-*` names in code comments, ds-demo's anti-leak guards looking for a vanished crate, the custodian's doc. Second pass: crosses counted from the Pass qualifier (ds-reference, ds-demo), notes in duel.json (retry 50), laws.json (the goalkeeper is not cover), keeper.json (SIM 124's rule), the v2 record format, ds-demo's `--html` example. Third pass: the doc of `move_agents` and `check_shot_crossing`, the comments on "dice" (outcome, context, save, ball, thought). Fourth pass: ACTIONS' italics and composure, the "set pieces" root removed. **Open:** event variants never produced (`RandomEvent` and five others: removing them changes the save format, goes with an ADR).

Test count 589 against 605 `#[test]`; `rules.rs` cited in CONTRIBUTING/ACTIONS/README but does not exist (it is plugins/referee.rs); ACTIONS.md stuck at SIM 76 with the old duel and wrong italics; ADR-002 "accepted" and "superseded" in the same STRUCTURE.md; `sheet.toml` and balance ".toml" that do not exist; _index.md with non-existent crates (ds-metrics, ds-data, ds-gen) and without the real ones; `pcfm-*` names in many docs and in an anti-leak guard looking for a vanished crate; doc of `move_agents`, keeper.json, laws.json (goalkeeper as cover), duel.json (retry 30 vs 50), `MatchConfig` (non-existent toml file), record format v1 vs v2, `ds-demo --help` with an `--html /tmp/…` example that always fails; many comments on "die"/dice against ADR-035; `RandomEvent` and 5 other event variants never produced; `EventType::Cross` never emitted but counted by ds-reference, ds-demo and GUI (the metric is excluded as "not comparable" with a false motivation).

## Order recommendation

1. **A1-A5, A7, A17, A18**: real, small bugs, each with its SIM bump and a test (A17/A18 without bump).
2. **E1-E3**: make the tests guarding the principles capable of failing again (determinism, plane A).
3. **B1**: close the vault (no whole latent outside ds-db/orchestrator; the engine asks for derived values) — it is the most serious violation of "one crate per responsibility" and goes with an ADR.
4. **C1, C2, C6**: a single source for goal/area/radii, and `ticks_per_second` either true or constant.
5. B2-B4 and D's redundancies: architectural decision (ADR) before touching.
6. Documentation F: a single doc-only pass.

## Second pass (2026-11-24, night)

Relaunched the analysis with the same 8 analysts, starting from this file. New findings and entries closed but not entirely, in order of priority.

**High (change the match or open plane A)**
- S1. ✅ (SIM 200) Goal lost with the ball just past the line (0-11 cm) at the end of a tick: the goal wants the whole ball, `out_of_play` the centre, and assigns a goal kick (ball.rs:121, 250; referee.rs:156). The throw-in also goes to the whole ball (Law 9).
- S2. ✅ (SIM 200) The lofted ball is valued towards the interception point of the run, the engine kicks it where the teammate is now (read.rs:1445, thought.rs:438).
- S3. ✅ (SIM 200) The imagined header: `closing = i64::MAX` always gives full pressure; the force counted twice (lib.rs:637, read.rs:457, 1060).
- S4. ✅ (SIM 200) Fixed weight 0.85 on the high shot (read.rs:921): a weight per option against ADR-052.
- S5. Passes during the penalty series (Law 10): the test uses a seed chosen because it does not happen (extra_time.rs).
- S6. ✅ (SIM 200-201: `World` filters by sheet; the test reads the whole engine with a literal name; `PlayerLatents` without `Debug`; the public door documented) `GroundTruth::characteristic(name)` remains public and generic; the `World`s forward it without looking at the sheet; the ADR-112 test does not read plugins/mod.rs; `World::top_speed` dead; `PlayerLatents` with public fields and `Debug` in ds-db.
- S7. ✅ (SIM 201) The engine still puts the actor's readings into the scene (`horizon_cm`, `kicker_nerves`).

**Medium**
- S8. ✅ (SIM 228) Goalkeeper sent off or carried off: the gloves pass immediately to the teammate on the field closest to his goal (Law 3, DD-101/ADR-121); before, nobody took the gloves until the stoppage and every shot on target was a goal.
- S9. ✅ (SIM 201) `deflect_ball` does not deflect a Loose ball or one carried onto the post.
- S10. ✅ (SIM 200) `visible_to`/`nearest_to_point` see sent-off players; the record lists them among the twenty-two and the tools count them.
- S11. ✅ (SIM 200) Pressure names the closest teammate, not the carrier.
- S12. ✅ (SIM 200) Offside is cancelled if the pass misses the target or is deflected (Law 11).
- S13. ✅ (SIM 201) "Last touch" different for out and goal (`Touches` against possession).
- S14. ✅ (SIM 200) Clear chance denied plus advantage: red and play continues (Law 12 wants yellow).
- S15. ✅ (SIM 200) An impossible substitution (sent-off man) occupies a Law 3 place forever.
- S16. ✅ (SIM 200) Pass and clearance drift from the absolute sign of `dy`, not from the foot.
- S17. ✅ (SIM 201) `Hold` without the loss (two measures of keeping the ball); `brings()` computed and thrown away, `progression_*` dead.
- S18. ✅ (SIM 201) Throw and clearance imagined with an average kicker; the imagined goalkeeper with hand-written 3000/400/200; `POST_RADIUS_CM`.
- S19. ✅ (SIM 200) A substitute's understanding read with three fallbacks (0.0, 0.5, base).
- S20. ✅ (SIM 200) Possession counts the ticks of the penalty series.
- S21. Tools: scoreboard numbered from 0; lost passes in ds-reference (deflected, played first time, offside); goalkeeper by slot in GUI and ds-reference; `--instruct` on the absolute tick; substitutes' notes; TUI referee.
- S22. `MatchRules.duration_minutes`, `half_time_minute`, `Match.seed` never read; `MAX_SUBSTITUTIONS` double of `subs_allowed`; 10 tick/s still in calculator, orchestrator and tests.
- S23. ✅ (SIM 201) Dead keys: `influence.json` (five), `reception.json` (two), `decision_bias` with two meanings, `speed_ref_cm_per_tick` with two meanings.

**Low (documentation and redundancies)**: doc of B5 in the engine (lib, engine, simulate, save, driver), `sheet.toml` in STRUCTURE, ACTIONS (courage and exit already done), README (engine 184), SOURCES (statuses "sourced" on arbitrary values, old formulas), `MatchEvent` time fields, `why.rs` with 5250/10500/3400 and a minute different from the chronicle, `LawsBalance` and `Law1` two parsers, `MovementBalance`/`KickBalance` not cached, copies (cone, `check_shot_crossing`/`check_goal_line`, foot, composure, tired), tests (knock with "carried off", incomplete repertoire, double tests, fixed ids in tests, `reach_has_one_value`), workspace metadata.

## Third phase: a correct engine before calibration (agreed on 2026-11-24 with the maintainer)

The maintainer's goal: "start with a stable and correct engine"; remove calibration where the gap comes from a bug.

1. **Rule checks over many matches** (`tests/cases/laws_hold.rs`): over many seeds, at every tick of the record, the Laws as assertions: at most eleven on the field and always a goalkeeper (Law 3); no sent-off player in play; goal only with the whole ball past the line, between the posts and under the crossbar (Laws 1, 10); every restart to the right team and of the right type (Laws 15-17); substitutions within the limit; offside only on a teammate receiving. A light seed in the gate, many seeds `#[ignore]`.
2. **Every violation corrected**, one SIM per block, with a guard; relaunch until checks are clean.
3. **At every round (including point 4, asked by the maintainer):** measure of the 22 metrics; every out-of-band metric is a clue: look in the events of the furthest matches for the causal chain, decide **bug** (correct it, SIM + guard) or **calibration** (right mechanism, arbitrary parameter: note it, do not touch it looking at the metric, A5-bis). Outcome in a table "metric | out of band | cause found | bug or calibration" in the measure of each SIM in `L0-CALIBRATION.md`.
4. Then the remaining entries of the second pass (S5, S21, S22, H's redundancies) and L0's closure (≥16/22 in band, every out-of-band explained), then L1.

Status at the time of writing: SIM 200 and 201 on main; SIM 202 (points 1-2) closed, below.

**SIM 202 (2026-11-24, DD-62).** Point 1 done: `tests/cases/laws_hold.rs` (seed 42 in the gate, 42..142 with `--ignored`, `LAWS_FROM`/`LAWS_TO`). Two violations found and corrected: (a) the goal without the ball's measure (post and crossbar axes at one radius outside, the ball's radius counts, `in_the_goal_mouth` the sole judge, `crossbar_thickness_cm` removed; guard `the_ball_has_a_size_at_the_goal`); (b) offside on the loose ball with the pass tick (`MatchState::offside_played`). After: 100 matches out of 100 clean. Measure: **6 out of 22**, with the clue table in `L0-CALIBRATION.md` ("The measure of 202"). **Next:** point 3, follow the table's clues, starting from own goals (×10) and yellows (bug candidates).

5. **Faster tests** (requested by the maintainer on 2026-11-24): measure each test's time and find the slowest; reuse simulated matches (`tests/support` cache); shorter matches where the rule allows; group goldens and seeds in one release run; `opt-level` of dependencies in the test profile. Constraint: no coverage lost.

## Third pass (2026-11-24, morning)

Same 8 read-only analysts, at HEAD `5eafc14` (SIM 202), with the 202 gap table as clues: every out-of-band metric treated as a bug to find, never as a number to retouch (maintainer, 2026-11-24). Duplicates merged; in parentheses the areas that found them. The probes on own goals (62 own goals on 42..101): in 42 the goalkeeper was within 2 m of the ball in the last 15 ticks, in 61 within 5 m; almost always a slow ground ball (4-6 m/s).

**Block 1 — the goal and balls towards the goal (own goals ×10, goals, corners)**
- T1. ✅ (SIM 203) `intercept` predicts the meeting at full maximum velocity and without braking; movement runs at 75/90 (`contest_pace_share`) and brakes to arrive: whoever goes on the ball aims at a point too far ahead, arrives late, aims further ahead; the goalkeeper ends up on his line while the ball goes in (seed 49, ticks 44309-44325). ADR-052 (space; probe).
- T2. ✅ (SIM 203) The failed control lets the ball pass through the body at half speed (`receives_loose`, heavy touch, `deflects_the_pass`); only `off_the_body` makes it bounce: a defender who miscontrols escorts it towards his own goal (space, engine).
- T3. ✅ (SIM 203) The goalkeeper never meets a ball that is not a shot: `check_goal_line` gives the goal without `keeper_meets_the_shot` (engine; interrupted session).
- T4. ✅ (SIM 203) Goal lost with a slow ball: the crossing wants `prev.0 <= length` but the whole ball is past only at `length + r`; between the two the goal disappears and becomes goal kick or corner (S1 half closed) (rules, space, engine).
- T5. ✅ (SIM 203) The held save leaves the ball past the line: in the same tick `restart_if_out` gives the corner (rules).
- T6. ✅ (SIM 203) The wall on the shot looks only at the ball at the end of the tick, not at the small steps: a 25 m/s shot passes through the defender (boundaries, engine).
- T7. ✅ (SIM 203) `play_clearance` (first-time clearance) does not record who kicks: stale last touch for goal kick, throw-in, goal/own goal (engine; interrupted session).
- T8. ✅ (SIM 203) "Shot on target" judged on the aimed point and without the ball's radius (`resolve_shot` `on_target`, `header_at_goal`); `in_the_goal_mouth` is not the sole judge as 202 declares (all).
- T9. The "on the run" first touch can bring the ball towards his own goal and he does not decide until he reaches it (space).
- T10. ✅ (SIM 223, ADR-115) In the tick goal and lines are judged before contacts: no goal-line save in the last stretch (boundaries). Touches the phase order (B9): with an ADR.

**Block 2 — the measure (ds-reference)**
- T11. ✅ (RUN 36) The band was inflated: 1017 Wyscout eventId 9 attempts with tag 101 over 380 matches (2.676/m = the goals); excluded, saves 6.695 ± 2.823 and the engine's 5.27 is in band (tools).
- T12. ❌ (RUN 33) Disproved: `engine.rs:63-66` counts only `EventType::Pass`; throw-ins, corners, goal kicks and free kicks are events of their own. Restarts played as a ball in motion stay in T17, but 0 Pass within 5 ticks of the whistle and 0,85/match within 20 ticks.
- T13. Real fouls and yellows count offences the engine does not know (simulation, time wasting, protests) (tools).
- T14. Penalty-series events enter the counts (engine).
- T14-bis. Stoppage: the real band is the last Wyscout event (380 matches, 1.488/4.083 min); the whistle is not among its events, so it is a lower bound, not the added time the engine measures at `HalfTime`. `compare` marked both rows as comparable (`lib.rs:138`). Corrected: `comparable()` excludes them; the band stays as a lower bound, no second retouched (tools).

**Block 3 — the Laws**
- T15. ✅ (SIM 203) Law 7: the foul with advantage adds 20 s; substitutions and injuries 0 (all).
- T16. Law 12: yellow only for the sliding tackle from behind and the clear chance; missing the interrupted promising action, standing recklessness, repetition (all). The red for violent conduct cannot trigger (threshold 103.5 cm/tick against a maximum run of about 83 in a contest) (data).
- T17. Partly closed (SIM 226, DD-99/ADR-119): Law 15, the throw is a hand throw to a teammate chosen by the taker and does not score directly (Law 10: exit over the goal line); the two twins are in `read.rs` and `ball.rs`. ✅ The indirect free kick is also closed (SIM 229, DD-102/ADR-122): the back-pass taken with the hands by the goalkeeper gives the indirect free kick from the contact (from the area line if inside) and the taker's goal does not count without another touch (Law 12 and 10); twins in `keeper.rs` and `ball.rs`. ✅ **First act of the other restarts closed at SIM 231 / DD-104 / ADR-124:** the taker's scene knows the ball is dead, so it offers no carry, wait or `Shift`; passes, shots and clearances remain the player's choices and the fallback is a long kick with the already-declared distance (twin `a_restart_taker_does_not_run_with_the_ball`). Only the frequency of restart passes remains open: it needs its own source, not a band (A5-bis).
- T18. ✅ (SIM 203) Law 16: at the goal kick opponents stay in the area; Law 15: no 2 m at the throw-in (rules, engine).
- T19. ✅ (SIM 203) Law 8: the second-half and extra-time kick-off with the players where they are; no switching ends (rules, engine, tools, tests).
- T20. ✅ (SIM 203) The "clockwork" interception (`FLIGHT_TICKS`): `Interception` without touch, possession flipped, offside signs that remain (rules, engine).
- T21. ✅ (SIM 203) Law 11: offside is not marked at the shot (the rebound of whoever was beyond is not punished) (tests).
- T22. Minor: ✅ side of the restart near the flag (no SIM: already implemented); ✅ back-pass taken with the hands (SIM 229, DD-102/ADR-122: indirect free kick from the contact, Law 12 and 10); ✅ `denial`, wall and clearance read the current goalkeeper, not the slot: the first two from SIM 228/ADR-121, the clearance from SIM 230/DD-103/ADR-123 (twin `the_clearance_pressure_follows_the_gloves_not_the_slot`). ✅ The card says whether the red is a second yellow (SIM 227, DD-100/ADR-120): `second_yellow` is written at the moment of the card; season discipline keeps deducing it. ✅ The goalkeeper sent off in play passes the gloves immediately to the teammate closest to his own goal, read from `spatial.goalkeeper` in play (SIM 228, DD-101/ADR-121; twin `the_gloves_pass_at_the_send_off_not_at_the_stoppage`). T22 closed.
  - **Side of the restart near the flag (closed in documentation).** `out_of_play` (`referee.rs:162-200`) gives the restart always to the right team: out over the touchline → `last.other()`, goal line with last touch by the defender → `defending.other()` (corner), goal line with last touch by the attacker → `defending` (goal kick). The point near the flag is on the crossed line: y = 0 or `width` for the corner, y clamped for the throw-in; `restart_taker` (`set_pieces.rs:272-283`) chooses the taker among the wide sides from the same half of the field, covered by `restarts_go_to_the_man_whose_role_and_foot_fit`). If in the same tick the ball is beyond both lines, precedence goes to y (touchline): the type and point of the restart change, not the team. There is no source in the repo on the crossing order of the two lines: it remains a declared limitation, no number, gate or behaviour change (A5-bis), hence no SIM bump. With LUNA the finger is the line crossed and the ball's position; the moon is the player who reads from which side the restart comes and positions himself as taker or receiver, without the rule imposing a gesture on him.

**Block 4 — offside in positions**
- T23. ✅ (SIM 225, DD-98/ADR-118) the forwards of the block are no longer beyond the line: with the ball they wait on the penultimate opponent's line, short by the same margin as the run, even without a task. Returning to the block after the change of possession remains the space rule as it was.
- T24. ✅ (SIM 203) `Hold`: the role's place (`anchor`) is not brought back into play; the line-reading error always forward (200 cm written) against a margin of 50 (orchestrator).
- T25. ✅ (SIM 203) `foresee` raises towards 0.5 a zero confidence that comes from a certain fact (offside, ball in one's own goal) (orchestrator).
- T26. The through ball is not limited to the field and has no check or error (orchestrator).

**Block 5 — what the player predicts is what the engine executes (ADR-052)**
- T27. The imagined clearance goes down to 40 m in a linear flight; the executed one is always at full power (about 50 m in flight, then bounces) (orchestrator, data).
- T28. ✅ (SIM 203) The imagined shot always has the strong shot's speed (`speed(0.85, 0.5)`): the set piece overvalued (orchestrator, data).
- T29. ✅ (SIM 204: the header clearance only on their own ball; no official header shot; SIM 205: whoever arrives in the tick contests) The header at foot-shot speed; every high ball won in the opponents' box becomes a shot (no flick-on); in their own half every high ball is cleared, even a teammate's pass (orchestrator, engine).
- T30. `first_time` chooses on a poorer scene than `decide` (no carry, `Hold`, through balls, heights): A8 half closed (orchestrator).
- T31. ✅ (SIM 203) With all options filtered the lowest slot wins (the goalkeeper): `NEG_INFINITY` and tie-break by slot (orchestrator).
- T32. ✅ (SIM 203) The still receiver decides immediately, without his decision time (engine).
- T33. The rest: only the pass looks one step ahead (non-bug for ADR-101, DD-76: the lofted ball stays out of OI-116); the 11 m minimum of the spread is not in the thinking; `Advance` imagined beyond the area limit; the throw with the ground pass's speed; `Hold` without the loss (S17 half); clearance and throw imagined with an average kicker and `keeper_off` 3000/400/200 (S18 half); the pass into a teammate's run not seen; shot from the body, not from the ball; clearance pressure from the ball; rolling and flight discretization different from the imagined one (2.6%) (orchestrator, space, engine).

**Block 6 — guards and documents**
- T34. `laws_hold` does not check what it declares (goalkeeper per tick, who takes the throw, corner against last touch, offside on the receiver), skips extra time and penalties (S5 still covered by a chosen seed), lacks the inverse check "every whole ball between the posts is a goal" (tests, rules).
- T35. `anti_leak` cuts `balance.rs` at the first `#[cfg(test)]` (lines 357-725 unread); looks only for `.resolve_choice(`; hand-written file lists (boundaries, tests).
- T36. Tests that cannot fail (different seed with different fixture in the test-runner, tautological `verify`, `functional_l0` and others); test comments and README stale (tests, tools).
- T37. Redundancies: `ball.json`, `laws.json`, `movement.json`, `profiles.json` read twice (B8); the ball's radius taken from `ds_orchestrator::read`; `World::characteristic` silent in release; sheets that do not say who writes score and offside (boundaries, data).

**Status (SIM 203):** T1-T8, T15 (advantage; substitutions and injuries at 0 s remain: a source is needed for the seconds), T18 (goal kick; no 2 m at the throw-in), T19, T20, T21, T24, T25, T28, T31, T32 done. The others open. **Order:** block 1 (SIM 203), then 2 (honest measure, without SIM), then 3, 5, 4, 6; one SIM per block or coherent group, each with its guard, C2 and measure with the table. Then a fourth pass.
