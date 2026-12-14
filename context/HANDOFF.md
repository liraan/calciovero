# Handoff: carrying on the work without Claude Code

**What it is.** The instructions for an operator (opencode or another AI) who carries on the work when Claude Code is not there (tokens spent, session closed). Read it with `CLAUDE.md`, `context/RULES.md` and `context/STATE.md`; the prompt to introduce yourself is `context/NEW-AI-PROMPT.md`, role "operator". Claude Code keeps it up to date at every step; the operator adds a line to the register at the bottom.

## 1. Who writes on `main`

**Since 2026-12-06 the chain lives in its own repo** `calciovero-chain` (`context/prompts/OPENCODE-CHAIN.md`): one scheduled tick, one opencode agent per role with hard permissions, the maintainer on Matrix, Claude Code through the bridge (`target/bus/cv-claude-in.jsonl` / `cv-claude.jsonl`). Nothing is merged without the maintainer's `approva`; the coordinator merges approved rows following `context/prompts/OPENCODE-COORDINATOR.md`.

## 2. At the start of every session

1. `git status` and `git log --oneline -5`: uncommitted work is verified (C2) and closed before anything else.
2. Read `context/STATE.md` (the bookmark "Last commit verified", "Where we are", the **Next**) and the queue below.
3. If another agent builds in the same folder, use a build folder of your own: `CARGO_TARGET_DIR=target-<name>` (otherwise Windows locks the test executable, error LNK1104).

## 3. The rules that are not broken (in short; the real text is in `CLAUDE.md` and `RULES.md`)

- **C2 green before every push:** `cargo build --release`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `bash context/scripts/session.sh check changed` (only the tests that guard the touched files; a shared module, another core crate or `Cargo.toml`/`Cargo.lock` select the whole suite), `cargo run --release --bin ds-test-runner -- --check --seed 42`, `bash context/scripts/gates.sh`. `session.sh close` runs them in order; the real text is `RULES.md` C2.
- **A5-bis:** never choose a number by looking at the metric. **A metric out of band is a bug to find**, in how a player sees, thinks, moves, in how the Laws are applied, or in the measure itself. L0 closes at 24 of 24 (maintainer, 2026-11-30).
- **Never change the threshold of an existing test.** If a guard fires after a fix, it is a clue: investigate and write it down, do not loosen it (the review of 2026-11-24 did it: the mistake not to repeat). When a guard's *scene* rested on what the fix changed (a man standing where the run ends, a "fast" man fast only against the old pace), the scene may be corrected to say what the guard means, never its threshold, and every such change is written in the CHANGELOG entry for the maintainer to review.
- **No dice** (ADR-035), no `f64::powf`/`powi` (not deterministic across platforms: `ds_core::dmath::powf`), the vault shut (ADR-112: the characteristics are read only by the actor in `ds-orchestrator`).
- **Commit in two steps:** first the work *without* `context/STATE.md` (with `Delegated-Decision: DD-n` if there is a delegated decision, and `Co-Authored-By`), then the bookmark commit that brings "Last commit verified" to that hash, with the `Verified:` trailer of `RULES.md` C4 (`C2-green`, `C2-ridotto` or `C2-not-run (<reason>)`; `docs-only` is not an allowed value). A commit that touches `RULES.md` carries `Rules-Audit:`. No force-push, no tags. If the push is refused because `origin` has a new commit (the maintainer edits from the website), rebase your unpublished commits: `git reset --soft HEAD~1` (the bookmark), `git stash` STATE.md, `git rebase origin/main`, `git stash pop`, the bookmark redone with the new hash.
- **The repository is in English** (documents, comments, commits, the screens' words); translations of the documentation come later as side files (`README.it.md`).

## 4. The queue, by priority

**Roles.** *With Claude Code active:* Claude Code is the only one on `main`; the operator works in his worktree `calciovero-oc` on a branch `fix/<name>`, one cause per `SIM_VERSION`, report in `target/opencode-run.txt`, and Claude Code brings the patches into `main`. *With Claude Code stopped* (tokens spent, the maintainer says so): the chain goes on by itself (`context/prompts/OPENCODE-CHAIN.md`), merging only what the maintainer approves; every commit a line in [`context/REVIEW-QUEUE.md`](REVIEW-QUEUE.md), from which Claude Code restarts (`context/prompts/CLAUDE-RESUME.md`). The earlier queue (branches A0-A9, B0-B, up to SIM 250) is in [`captures/HANDOFF-QUEUE-ARCHIVE-2026-12-01.md`](captures/HANDOFF-QUEUE-ARCHIVE-2026-12-01.md).

**State on 2026-12-01 (night):** engine SIM 260 on `main`; SIM 261 (the imagined run, DD-137) is on the branch `sim-261-imagined-run`, not merged: measured 17 of 24 (21 at 260), the passer turned too optimistic, for the maintainer to decide; season SEASON 13. L0: 24 of 24 metrics comparable (DD-128), 21 covered with the envelope (`L0-CALIBRATION.md` §260). The maintainer's order of 2026-12-01: every metric as an effect of what the players decide, with LUNA and partita vera; the causes are in `L0-CALIBRATION.md` ("The four uncovered as effects", "Where the play lives", "The receiver's room and the shot on target", "The tactic as a cause"). L1: the coach's rings 1-7 (the 7th, the agenda, ADR-129); every screen reads `ds-screens` (ADR-131).

1. **L0, the play that does not advance.** The engine plays 71% of its acts in its own third (real 30%), passes back two to four times as often as a real player and forward half as often; its receivers are *freer* than real ones (StatsBomb 360), so the cause is the passer's thought: he believed the opponents faster than the engine makes them. SIM 260 made the first man to cut a pass go when it is struck (DD-134); SIM 261 (DD-137, the maintainer's choice "from their seen motion") imagined the others as the engine's average man, accelerating from the motion he sees: the passer became more optimistic than the engine, passes rose to 1295 a match and the forward pass did not rise; kept on the branch `sim-261-imagined-run` for the maintainer (`L0-CALIBRATION.md` §261 there). Then: why a shot aimed inside the frame ends wide (28,7% of the engine's "on target" shots end in a goal kick; DD-135 now counts on target as the sources do: 5,60 against 8,68).
2. **L0, the tactic.** The engine's High block defends no higher than its Mid one and does not take shots away from the other side; every tactic plays narrower than a real side (`L0-CALIBRATION.md`, "The tactic as a cause").
3. **L1, the season's realism** (decision Y, `ds-standings --example season_realism -- 42..44`): 1 of 6 after SIM 255; goals a match are L0's (point 1). The top scorer has no multi-season real source in the repo.
4. **L1, the open rings:** the plan on the estimated opponent (second half of ring 6); injuries switched on when `muscle_limit` has its verified source (ADR-125); the moment of the substitutions from the coach's roots (ADR-127); the agenda's remaining principles (the assistant's declared style, the summary of skipped weeks, the first-time explanations); the other screens into `ds-screens` (the table, the squad, the board).
5. **Audit:** hidden dice in the mechanisms not yet passed (ties broken by list order, choices that depend on the frame, numbers without a source), each with a twin and a SIM.
6. **GUI, the Exact experiment** (maintainer, 2026-12-01: "exact mi piace molto come filosofia"): [expo/exact](https://github.com/expo/exact), a Rust framework for native apps (Contract for the views; a Rust data source `DataSource::query(source, args)` with long-lived state; a deterministic clock; a verification driver with screenshots). Pre-1.0, MIT. Prototype outside the repo, in WSL `~/cv-agenda` (`exact new --rust --with linux`, English): `ds-career`'s `Career` as the data source; it builds (16 min cold, 1 min incremental), a headless screenshot and taps work (the engine plays the first match day from a tap), 2 of 2 Contract tests; feedback to Expo set to never. Next: a GPU canvas replaying a recorded match (Android too), then a written decision (ADR) by the maintainer. egui stays the reference GUI; `ds-screens` makes either a thin adapter.

## 5. The proven procedures

**A change of the engine's behaviour (a SIM).**
1. The fix and a guard test.
2. `SIM_VERSION` + 1 in `L0-match/crates/ds-match/src/save.rs`.
3. The goldens: `cargo test --release -p ds-match --test suite -- golden_l0` fails and prints `left:` (the new one) and `right:`; copy `left` into `EXPECTED`, `EXPECTED_INSTRUCTED` (`tests/cases/golden_l0.rs`).
4. The seeds: `cargo run --release -p ds-reference --example seed_scan_probe` gives the first seed from 42 whose cup tie reaches penalties (`CUP_SHOOTOUT_SEED` in `tests/support/mod.rs`, `SHOOTOUT_KICKS_SEED` in `tests/cases/extra_time.rs`), the cup golden `EXPECTED_CUP` with its hash, and `LEVEL_AT_90_SEED`, `DECIDED_AT_90_SEED` (`extra_time.rs`) and `HEADER_OFFSIDE_SEED` (`tests/cases/audit_fixes.rs`).
5. The measure (since SIM 246 the reference is the bundle of several sources, DD-121/122/123): first `ds-reference bundle --manifest L0-match/reference/bundle.json --out <target>/bundle-flat.json` (with the bare manifest the real side is empty), then `ds-reference compare --reference <target>/bundle-flat.json --seeds 42..101` (about 24 minutes with the envelope) and the season `--seeds 42..421 --no-envelope`; the count always in two columns, Mid/Normal and envelope.
6. The documents: the entry in `L0-match/CHANGELOG-SIM.md`; "The measurement of N" in `context/plans/L0-CALIBRATION.md`; the DD row in STATE; the ✅ in `CODE-AUDIT.md`.
7. The season's small golden changes too (`L1-season/crates/ds-standings/tests/season.rs`, `SMALL_GOLDEN`).

**A change of the season.** `SEASON_VERSION` + 1 (`L1-season/crates/ds-season/src/lib.rs`), the entry in `L1-season/CHANGELOG-SEASON.md`, `SMALL_GOLDEN` from its `left`. The whole Serie A: `cargo test --release -p ds-standings -- --ignored the_first_series_is_played_whole --nocapture` (about 14 minutes).

## 6. Traps met

- `cargo fmt` reformats: before replacing a piece of code, read it again as it is now.
- Pedantic clippy: the first paragraph of a doc comment is short; `f64` comparisons with `total_cmp`; `needless_collect` must be allowed where the collect is the parallelism (`ds-matchday`); items (a local `struct`) before statements.
- `PlayerLatents` has neither `Debug` nor comparison (S6): in tests compare the values one by one, with `to_bits`.
- `ds-demo`'s matches are not `ds-reference`'s fixtures: to investigate the measure, use the fixtures (`ds_fixtures::match_fixture`).
- The probes in `tools/ds-reference/examples/` carry `#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]` at the top; those that a measure in `L0-CALIBRATION.md` cites are committed, one-off traces are not.
- `git add tools/ds-gui-android` also takes the untracked `dist/`, which stays out of the repo: unstage it before committing.
- A long measure can be stopped by the system when memory is short (it is not a failure): run it again with the machine freer (WSL shut down, one cargo job at a time).
- **Gortex's daemon can fall** (2026-12-01: `daemon not reachable`, then an MCP call refused for a reset session). Check with `gortex daemon status`; if it is down, the maintainer allows restarting it with `gortex daemon start --detach`. The index exclusions for this repo (the preview backups, `.opencode/`) are in Gortex's global configuration (`gortex config exclude list`), not in the repo; the previews' `_runtime` stays indexed by the maintainer's choice, and its 3 orphan WebSocket contracts are false positives.

## 7. The protocol with Claude Code present

From 2026-11-25 to 2026-12-02: the open-ended loop of `OPENCODE-LOOP.md` (retired; in git history), then the chain. Claude Code writes the orders in `target/opencode-orders.md`; the operator appends the reports to `target/opencode-log.md`, one under the other. The old checkpoint exchange (`claude-checkpoint.txt`, `opencode-run.txt`) is superseded. **The operator neither writes nor pushes on `main` while Claude Code is active** (RULES C1, decision O): on 2026-11-29 three commits on `main` came from opencode with wrong trailers; it does not happen again.

Claude Code writes `READY <n> <hash>` in `target/claude-checkpoint.txt`; the operator tries that commit in his worktree `C:\Users\liraan\calciovero-oc` and writes the report in `target/opencode-run.txt` (`RUN <n>`). `BUSY`: wait. `STOP`: stop.

## Register

| Date | Who | What | Commit |
|---|---|---|---|
| 2026-11-24 | Claude Code | SIM 203-204 (10 of 22); L1 steps 1-4, first rings of 5 and 6; editable world; documentation cleanup; this file | `db5221b` |
| 2026-11-24 | Claude Code | SIM 205 (T29 closed); opencode's review (7/10: good discipline, stops at the first cause, had loosened a threshold); the rule on thresholds | `19050bd` |
| 2026-11-24 | Claude Code | SIM 206 as a patch for the operator (L0 to opencode, maintainer); L1 step 7, first ring (discipline) | `be3273b` |
| 2026-11-24 | Claude Code | L1 step 5, second ring (the human place, adaptability, DD-70); the handover to the operator as the only writer: `prompts/OPENCODE.md`, `REVIEW-QUEUE.md`, `prompts/CLAUDE-RESUME.md` | `1275a83` |
| 2026-11-24 | Claude Code | cleanup (files, branches, worktrees); the coach's study; the small season played once in the tests | `aa0cfd1` |
| 2026-11-24 | Claude Code | decision BM; the discipline on the text of the CGS (`0984db5`); the coach's ring 1 | `cc9748a` |
| 2026-11-24 | Claude Code | the coach's ring 2, rotation | `c2a1f2a` |
| 2026-11-24 | Claude Code | the week, first ring (`ds-week`) | `f95fc57` |
| 2026-11-24 | Claude Code | decision BN; `ds-career`, `Season::input` | `969c35b` |
| 2026-11-24 | Claude Code | decision BO; `Career::watch`; the Android chain installed | `89902d5` |
| 2026-11-25 | Claude Code | SIM 206, the dribble is getting past the man (from opencode's report 15); the GUI BP on the branch `feat/career-gui` | `1dfb1ea` |
| 2026-11-25 | Claude Code | SIM 207, T9: own goals in band (0.90 → 0.23); 12 of 22 | `3980dd4` |
| 2026-11-25 | Claude Code | SIM 208, Law 7.3's added time: 14 of 22; 209 (the long ball) waits on a choice (RUN 17) | `89de419` |
| 2026-11-25 | Claude Code | SIM 209, the header below zero (RUN 18) | `3d9d845` |
| 2026-11-25 | opencode | SIM 210 (A0): the long ball looks one step ahead; goldens and seeds regenerated; measure 12 → 10 of 22 | `4a97817` |
| 2026-11-25 | opencode | SIM 211: the rebound after a block does not go straight back to who played it; goldens, seeds, guard; measure 9 of 22 | `b619af3` |
| 2026-11-25 | opencode | SIM 212: injury and forced change are one stoppage; goldens, seeds, guard; measure 9 of 22 | `8bf5962` |
| 2026-11-29 | Claude Code | SIM 248 measured (42..101: 16 of 20 with the envelope, 13 of 20 Mid/Normal); merges of `gui/refine-egui-studio`, `docs/gui-renders`, `feat/sql-stats-archive`; T12 closed in the documents; DD-123 (the 2017-18 season replayed); opencode's loop restarted with new orders; this page corrected (C2 and trailers) | see `git log` |
| 2026-11-30 | Claude Code | night loop, round 2: ADR-125 (the coach's ring 4, injuries between matches, DD-124), threshold not set until the source is verified; opencode on order 1 | `a36be57` |
| 2026-11-30 | Claude Code | ADR-125 mechanism: `ds-body` breaks the muscle at the end of the day (weight 0,5 + `injury_proneness` read in `ds-orchestrator`), `Injury`/`Recovered`, coach and career leave the injured out; off while `muscle_limit` stays null; 4 twins, 743 tests | `c07b9cf` |
| 2026-11-30 | Claude Code | RUN 105 bug 1 fixed (`count_by_actor`: the intercepted pass is the passer's, guard `an_intercepted_pass_is_the_passers`); README at the SIM 248 measure and 744 tests; the DD? A-E of RUN 102-106 written in `STATE.md` for the maintainer | `74a7741` |
| 2026-11-30 | Claude Code | DD?-A..E filtered with partita vera, LUNA and FM and rewritten in `STATE.md`; opencode's orders reordered 9, 8, 7 | `9735c6d` |
| 2026-11-30 | Claude Code | order 9 analysed by Claude Code (opencode closed): the missing throw-ins come from the tackle (13,39 real against 0,10) and the touch (8,41 against 0); the ball lives far from the line (within 10 m 30,5% real, 10,7% engine) and the won tackle never moves the ball; DD?-F for the maintainer; no number touched | `18eafeb` |
| 2026-11-30 | Claude Code | ADR-126 (DD-125): the won tackle strikes the ball, it does not hand it over; the pass to the flank from inside 2,3-5 times rarer than real, cause in `space_value` (DD?-G) | `7791a6c` |
| 2026-11-30 | Claude Code | SIM 249 (ADR-126): the won tackle strikes the ball; goldens and seeds regenerated; measure 42..101: 16/20 envelope, 12/20 Mid/Normal | `19d1b78` |
| 2026-11-30 | Claude Code | ADR-127 (DD-126, ring 5): the side brings its coach, who reads fatigue rounded by his root `coach_reading` and breaks the tie with the yellow card | `6650390` |
| 2026-11-30 | another Claude session | `0ebcd37`/`bbb8f84`: DD-1 closed with no code, `CREDITS.md` translated, paid sources suspended; written on `main` by another session (trailer `Verified: docs-only`, not C4), pushed with the maintainer's ok | `bbb8f84` |
| 2026-11-30 | Claude Code | SIM 250 (ADR-127, DD-126): the coach on the bench reads fatigue with his `coach_reading` and on a tie takes off the booked man; SEASON 12; ADR-128 (DD-127, ring 6: the takers named before the match); opencode's files left on `main` parked in `C:/Users/liraan/opencode-parked-2026-11-30` | `34a4066` |
| 2026-11-30 | Claude Code | the maintainer's decision: L0 closes at 24 of 24 metrics (the 4 not comparable made comparable with the source's definition); `CLAUDE.md` and `STATE.md`'s Plan aligned | `e060292` |
| 2026-11-30 | Claude Code | `STATE.md` cleaned: "Where we are" reduced to the current state, the diary up to SIM 248 archived in `captures/STATE-ARCHIVE-2026-11-30.md` | `fec4af9` |
| 2026-11-30 | Claude Code | the season realism tool (decision Y): `season_realism` against 11 real openfootball seasons; first measure 1 of 6, away sides win 50% (real 31%): an asymmetry to hunt as a bug | `23bef0d` |
| 2026-11-30 | Claude Code | ADR-128 implemented (SEASON 13): the takers named by the coach; a serious L0 bug found: in friendlies the away side wins 104 to 59 (probe `home_away_probe`) | `e86ac8d` |
| 2026-11-30 | Claude Code | SIM 251: each side stands in its own frame (`shape::place`; the home side played mirrored) | `5e25189` |
| 2026-11-30 | Claude Code | SIM 252: the tie of the run no longer reads the absolute coordinate (`TeamView::act_target`); identical sides now 14 to 14 | `89aa6e3` |
| 2026-11-30 | Claude Code | merge of `gui/android-shell` (decision BP); from opencode's `throwins-analysis` only the corner's test; repo audit: `nearest_to_point` removed, README at SIM 252 | `d6d3ea7`, `cd60a71` |
| 2026-12-01 | Claude Code | SIM 253: the corridors read from the attacker's left (`offball::corridors_from_his_left`), the pass to a man who went off goes on in the passer's direction (audit B1, B2) | `72ffb07` |
| 2026-12-01 | Claude Code | DD-128: every metric measured with its source's definition; 24/24 comparable, 20/24 covered | `e3ad9aa` |
| 2026-12-01 | Claude Code | aerial duels: the engine plays ~21 high balls against ~157 real, corners and goal kicks played safe (probes `restart_kick_probe`, `wyscout_aerials.py`) | `d331339` |
| 2026-12-01 | Claude Code | hidden-dice audit: no RNG in play; SIM 254, the header feels only the opponents' pressure (`header_pressure`) | `7219d78` |
| 2026-12-01 | Claude Code | SIM 255: an aerial duel only between the two sides, the exact tie in the air to the man nearer the ball | `7c75733` |
| 2026-12-01 | Claude Code | SIM 256 (DD-130): the keeper imagined for a space not seen stands where keepers stand at a shot (StatsBomb, 2.476 shots); the six-yard box was worth no chance | `f5f5ed3` |
| 2026-12-01 | Claude Code | SIM 257 (ADR-130, DD-131): a place without the ball is worth the ball he can give from it | `c677503` |
| 2026-12-01 | Claude Code | the cause analysis of the four uncovered (maintainer's order): a decision trace of 43.816 decisions; SIM 258 (DD-132) a missed long ball may go out, SIM 259 (DD-133, ADR-101 amended) the controlled long ball is worth his next pass: 21 of 24, throw-ins covered | `a74519e`, `1d1478c` |
| 2026-12-01 | Claude Code | "Where the play lives" (every metric as an effect, `choice_zone_probe`, `wyscout_choice_by_zone.py`); the receiver's room from StatsBomb 360 (engine receivers are freer); SIM 260 (DD-134) the first man to cut a pass goes once he has seen it struck | `3f034b0`, `9a6441c` |
| 2026-12-01 | Claude Code | DD-135: a shot is on target by what becomes of the ball (`ds-reference`: 8,80 → 5,60); the tactic's effects against real sides (`wyscout_style_effects.py`, `tactic_effects_probe`); the Exact prototype outside the repo | `816aa89` |
| 2026-12-01 | Claude Code | ADR-131 (DD-136): the crate `ds-screens`, one reading of the career for every screen; the desktop Posta and the phone's post read it; 32 crates | `b7b5231` |
| 2026-12-11 | Operator | SIM 264: pressure-coverage-hysteresis (thought.rs preserves coverage across brief None carrier interruptions), own_pass_spread/pass_candidates fixes (SIM 213/241/244) — 133 ds-orchestrator tests pass, clippy -D fmt OK, golden L0 hash mismatches from SIM_VERSION 263→264 (not regressions); REVIEW-QUEUE.md updated | `8a25330f` |
