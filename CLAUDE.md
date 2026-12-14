# Calcio Vero: instructions for Claude on resume

Respond in Italian. Work autonomously; ask only for choices that touch the doctrine or that the maintainer must make.

## First thing, on every resume
0. Read `context/plans/ROADMAP.md`: where the project goes, the phase we are in, and how to walk it.
1. Read `context/REVIEW-QUEUE.md` (the "open" lines: work done by the operator without you) and the queue in `context/HANDOFF.md` §4 with its register.
2. Read in `context/STATE.md` the bookmark ("Last commit verified") and the **Next**; the rest of the plans only if a line asks for it.
3. `git status` and `git log --oneline -5`: uncommitted work on disk must first be verified and closed.

## Project rules (non-negotiable)
- **C2 green before every push:** `cargo build --release`, `cargo clippy --workspace --all-targets -- -D warnings`, `bash context/scripts/session.sh check changed` (only the tests that guard the touched files; a shared module, another core crate or `Cargo.toml`/`Cargo.lock` selects the full suite), `cargo fmt --all --check`, `cargo run --release --bin ds-test-runner -- --check --seed 42`, `bash context/scripts/gates.sh`. `bash context/scripts/session.sh close` runs them in order; the reduced path `C2-ridotto` and the details are in `context/RULES.md` C2.
- **Commit in two steps:** first the work *without* `context/STATE.md`, then the commit of the bookmark that brings "Last commit verified" to that hash (the hook rejects a commit that touches STATE.md with the bookmark different from HEAD). No force-push, no tags.
- **Behavior change:** bump of `SIM_VERSION` (`ds-match/src/save.rs`), entry in `CHANGELOG-SIM.md`, golden and seeds regenerated, a guard test, measurement `ds-reference 42..101` written in `L0-CALIBRATION.md`.
- **A5-bis:** never choose a number by looking at the metric it produces.
- Delegated decisions: DD line in STATE.md and `Delegated-Decision: DD-n` trailer in the commit.
- One crate per responsibility (ADR-041): formulas in ds-calculator, Plan A only in ds-db/ds-orchestrator (ADR-112), chronicle only in the views.
- Commit with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Never secrets in commits.

## How L0 is closed
**24 of 24 metrics** covered by the declared range (maintainer, 2026-11-30): the four today declared not comparable (crosses, interceptions, the two stoppage times) are made comparable by measuring the engine with the source's own definition, fixed before measuring, never by moving a number. The range is DD-121's union of the sources' intervals (`cop` diagnostic; with a single source it coincides with mean ± 1 SD of ds-reference).
**Measured on the replay (maintainer, 2026-12-07):** the closing measure is the 2017-18 replay with the real fixtures, elevens and formation spells imposed from the data (DD?-D, option B), not test sides with generic tactics: same men, same shapes, so what still differs is the engine's. The coach module stays in L1 and is judged on the season (`season_realism`); "a real season with squad, tactic and coach" is the gate of 0.1, not of L0.
