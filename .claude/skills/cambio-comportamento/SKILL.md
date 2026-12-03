---
name: cambio-comportamento
description: The full kit of a behaviour change of the simulation (SIM_VERSION bump, CHANGELOG-SIM, goldens and seeds, twin test, ds-reference measure). Use whenever a change can alter a match's outcome.
---
# Behaviour change kit

Source of the rules: `CLAUDE.md` ("Behavior change"), `context/RULES.md`, `OPENCODE-CHAIN.md`.

1. **Twin test first:** write the guard test; it must be red on the current code.
2. Make the change. A5-bis: no number chosen by looking at the metric it produces (a source, the engine's physics, or the order gives it). No dice (ADR-035). Plan A only in `ds-db`/`ds-orchestrator` (ADR-112); formulas in `ds-calculator` (ADR-041).
3. Bump `SIM_VERSION` in `L0-match/crates/ds-match/src/save.rs` (a season change: `SEASON_VERSION` in `L1-season/crates/ds-season/src/lib.rs` and its CHANGELOG).
4. Regenerate goldens and seeds; the twin test is now green.
5. Measure `ds-reference 42..101` (skill `misura-l0`) and write it in `context/plans/L0-CALIBRATION.md`.
6. Entry in `L0-match/CHANGELOG-SIM.md` in the house style: what changed and why, the twin test's name, the measure before → after, metrics in band.
7. Close with the skill `chiudi` (full C2: a core crate is touched).
If the change raises one metric and pushes another out of its range: keep it on its branch and ask the maintainer (ROADMAP Phase 1 branches).
