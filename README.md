<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/calcio-vero-logo-dark.svg">
  <img src="assets/calcio-vero-logo-light.svg" alt="Calcio Vero" width="360">
</picture>

**An observable, deterministic football simulation.**  
*No black-box formulas. No hidden dice. No opaque outcomes.*

[![Status: early prototype](https://img.shields.io/badge/status-early%20prototype-orange)](#project-status)
[![Code license: MIT or Apache-2.0](https://img.shields.io/badge/code%20license-MIT%20%7C%20Apache--2.0-blue)](#license-and-links)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange?logo=rust&logoColor=white)](#watch-a-match)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/liraan)

</div>

Calcio Vero is an early-stage Rust prototype for a deterministic, inspectable football match simulation. It is designed for football fans, tacticians, and developers who want to follow, reproduce, and analyze a match. When an attack breaks down, you can inspect what happened: where the players and the ball were, which events unfolded, and what the observable match state reveals.

**This is not yet a playable management game.** You can run and analyze a basic friendly match in the terminal. The season and career systems are not yet integrated into a playable loop, and the desktop interface remains a prototype.

## Watch a match

You’ll need **Rust 1.85 or later (stable)** and **Git**.

Clone the repository, run the health and determinism checks, then watch a match on the text pitch:

[![Terminal match view showing a 2D text pitch and match activity](assets/demo-2d.webp)](assets/demo-2d.webp)

*Look for players and the ball moving on a 2D text pitch, alongside match events generated from a fixed seed.*

```bash
git clone https://github.com/liraan/calciovero.git
cd calciovero

# Run health and determinism checks (may take a few minutes)
cargo run --release --bin ds-test-runner -- --check --seed 42

# Watch a match on the text pitch
cargo run --release --bin ds-demo -- --seed 42 --tui
```

The first command checks the engine’s health and, on success, ends with `n/n checks passed`. To print a single frame instead of an animation, add `--frame <minute>`; for example, use `--tui --frame 30`.

Given the same inputs, seed, and engine version, the simulation reproduces the same match. This lets you revisit moments, compare changes, and report unrealistic behavior by including the seed and match minute.

Run `ds-demo --help` to explore the available options, including `--board`, `--why`, `--roster`, `--save`, and `--load`, as well as options for tactics and substitutions.

## Project status

| Area | Current status |
| --- | --- |
| **Match engine (`L0-match/`)** | A basic friendly-match simulation is runnable and deterministic; movement, actions, and event coverage are under active development. It currently emits a small core set of match events rather than all planned match incidents. |
| **Terminal tools (`tools/`)** | `ds-test-runner` runs health and determinism checks; `ds-demo` runs and inspects matches. |
| **Season systems (`L1-season/`)** | Standings, squad structures, and coach data are in place; there is no playable management or career loop yet. |
| **Desktop interface** | `tools/ds-gui-desktop` is a prototype with a tactics board and a 2.5D view derived from the match record. It is not a complete interface. |

## How the simulation works

The design separates information into three distinct planes:

* **Ground truth:** the state the simulation resolves on the pitch.
* **Observation:** what match events and statistics reveal.
* **Estimate:** what a manager infers from incomplete information. Scouting, for example, produces an estimate rather than access to a hidden lookup table.

Players perceive the match based on their position and attributes, then choose their actions. Internally, we call this perspective **LUNA**: players are modeled as people with their own perceptions, bodies, and techniques—not as stacks of probabilities. Tactics shape tendencies rather than scripting every touch, and the ball follows explicitly defined physical properties.

## Architecture

* **Layered separation:** the match simulation (`L0-match/`) and the season and career systems (`L1-season/`) are distinct layers, not coupled screens.
* **Explicit rules and balance data:** specifications live in `doctrine/` and `L0-match/specs/`; calibration parameters live in `L0-match/balance/`. Both are versioned and reviewable.
* **Deterministic replayability:** fixed seeds make behavior changes and regressions reproducible within the same engine version.

## Contributing without code

You don’t need to be a Rust developer to contribute:

* **Analyze behavior:** report unrealistic match moments, including the seed and match minute.
* **Review balance:** explore the parameters in `L0-match/balance/` and suggest changes; uncalibrated parameters are clearly marked.
* **Discuss tactics:** review the laws, formations, and specifications in `L0-match/specs/`.
* **Improve documentation:** run scenarios, report gaps, and help keep the documentation clear.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for detailed guidelines.

## Repository map

```text
doctrine/    foundations, vision, architectural decisions, and specifications
L0-match/    match engine, specs, balance data, and design notes
L1-season/   season- and career-level systems
tools/       ds-demo, ds-test-runner, and other applications
context/     project notes, plans, and working practices
assets/      logos and visual assets
```

## Key documentation

* [`doctrine/00-foundations.md`](doctrine/00-foundations.md) — core principles and architecture
* [`doctrine/STRUCTURE.md`](doctrine/STRUCTURE.md) — workspace layout and implementation scope
* [`L0-match/CHANGELOG-SIM.md`](L0-match/CHANGELOG-SIM.md) — simulation versioning rules
* [`context/`](context/) — project notes, plans, and working practices
* [`CONTRIBUTING.md`](CONTRIBUTING.md) — contribution workflow and checks

Run the workspace test suite with:

```bash
cargo test --workspace
```

## AI disclosure

AI tools may be used for drafting, brainstorming, and code review. Design decisions, specifications, balance tuning, and simulation behavior are reviewed and validated against the repository’s rules and checks.

## Support

* **Ideas and discussions:** [GitHub Discussions](https://github.com/liraan/calciovero/discussions)
* **Bug reports:** [GitHub Issues](https://github.com/liraan/calciovero/issues) — include the seed and match minute.
* **Support the project:** [Ko-fi](https://ko-fi.com/liraan)

## License and links

* **Code:** Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). See [`LICENSE.md`](LICENSE.md).
* **Assets and documentation:** Licensed under [CC BY-NC-SA 4.0](LICENSE-ASSETS).
* **Trademarks:** “Calcio Vero,” “Deep Simulator,” and the logo are project trademarks. The licenses do not grant trademark rights.

*All players, squads, and clubs are fictional.*
