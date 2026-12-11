<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/calcio-vero-logo-dark.svg">
  <img src="assets/calcio-vero-logo-light.svg" alt="Calcio Vero - Deep Simulator" width="360">
</picture>

**An observable, deterministic football simulation.**  
*No black-box formulas. No hidden dice. No opaque outcomes.*

[![Status: early prototype](https://img.shields.io/badge/status-early%20prototype-orange)](#project-status)
[![Code license: MIT or Apache-2.0](https://img.shields.io/badge/code%20license-MIT%20%7C%20Apache--2.0-blue)](#license-and-links)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange?logo=rust&logoColor=white)](#run-the-prototype)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/liraan)

</div>

Calcio Vero is an early prototype for football fans, tacticians, and developers who want to explore and help shape a deterministic football simulation where a match is understandable, not just playable. When an attack breaks down, you can inspect what happened—where players and the ball were, which events unfolded, and what the observable match state reveals.

**There is no playable management game yet.** You can run and inspect early match simulations in the terminal today, while full movement and behavior coverage, season systems, and a complete interface are still in development.

**Next step:** [Run the prototype](#run-the-prototype) to inspect a match locally, or jump to [Contributing without code](#contributing-without-code) if you want to test, balance, or review football behavior.

## Table of contents

- [Project status](#project-status)
- [Run the prototype](#run-the-prototype)
- [How the simulation thinks](#how-the-simulation-thinks)
- [Contributing without code](#contributing-without-code)
- [Repository map](#repository-map)
- [For developers](#for-developers)
- [License and links](#license-and-links)

## Project status

This is an **early prototype, not a complete game**.

| Area | Current status |
| --- | --- |
| **Match engine** | A basic friendly-match simulation is runnable and deterministic; movement and event coverage are expanding step by step (currently emitting a small core set of match events rather than all planned match incidents). |
| **Terminal board (`ds-demo`)** | 2D text board available to watch pitch positions and inspect match runs. |
| **Desktop interface** | Planned later behind the same engine; terminal inspection comes first. |
| **Season & career mode** | Not available yet. |

## Run the prototype

The terminal board shows player positions, ball movement, and match activity in plain text so you can follow a run and check how the simulation behaves.

![Terminal match view showing a 2D text pitch and match activity](assets/demo-2d.gif)

*What to look for: players and ball moving on the 2D text pitch alongside match events generated from a fixed seed.*

### Requirements

- Rust 1.85 or later (stable)
- On Windows, Git Bash or WSL

### Clone and run

```bash
git clone [https://github.com/liraan/calciovero.git](https://github.com/liraan/calciovero.git)
cd calciovero

# Run health and determinism checks
cargo run --release --bin ds-test-runner -- --check --seed 42

# Watch a match on the terminal board
cargo run --release --bin ds-demo -- --seed 42 --board
```

Using the same seed produces the same match sequence, making it easier to revisit a moment, compare changes, or report an issue. Note that first-time compilation in Rust takes longer than thirty seconds.

## How the simulation thinks

Calcio Vero is built around three ideas that keep match behavior inspectable:

- **Three planes of information:** what actually happens on the pitch (*Ground Truth*), what match events and statistics expose (*Observation*), and what a manager can infer with uncertainty (*Estimate*) are kept separate. Scouting is an estimate from incomplete information, not a hidden lookup table.
- **Players as actors, ball as physics:** each player reads the pitch from their own position and profile and chooses an action—tactics shape tendencies rather than controlling every touch. The ball follows declared physical properties (such as gravity, friction, bounce, and post deflection) so trajectories stay consistent.
- **Reproducible runs:** the same inputs and seed produce the same match flow, so you can trace positions and observable events instead of guessing behind opaque ratings.

## Contributing without code

You do not need to write Rust to help improve Calcio Vero:

- **Football observation:** spot unrealistic pitch behavior and note the `seed` and match minute.
- **Profiles and balance:** review or tune parameters in `L0-match/balance/` (explicitly marked until calibrated).
- **Rules and tactics:** help clarify football rules, team shapes, and specifications in `L0-match/specs/`.
- **Documentation and testing:** run scenarios, report issues, and help keep docs clear.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for guidelines and open areas.

## Repository map

```text
doctrine/    foundations, vision, architectural decisions, and specifications
L0-match/    match engine, specs, balance data, and design notes
L1-season/   season and career-level systems
tools/       ds-demo, ds-test-runner, and other applications
context/     project notes, plans, and working practices
assets/      logos and visual assets
```

## For developers

If you want to work on the engine or codebase, start with these documents:

- [`doctrine/00-foundations.md`](doctrine/00-foundations.md) — core simulation principles and architecture
- [`doctrine/STRUCTURE.md`](doctrine/STRUCTURE.md) — workspace layout and current implementation scope
- [`context/`](context/) — project notes, plans, and working practices
- [`L0-match/CHANGELOG-SIM.md`](L0-match/CHANGELOG-SIM.md) — simulation version change rules
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contribution workflow and checks

Run the workspace test suite and determinism check:

```bash
cargo test --workspace
cargo run --release --bin ds-test-runner -- --check --seed 42
```

## License and links

- **Code:** dual-licensed under either the MIT License or Apache License, Version 2.0 ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)).
- **Assets and documentation:** licensed under CC BY-NC-SA 4.0 ([`LICENSE-ASSETS`](LICENSE-ASSETS)).
- **Trademarks:** "Calcio Vero," "Deep Simulator," and the project logo are project trademarks; licenses do not grant trademark rights.

All players, squads, and clubs are fictional.

- [Repository](https://github.com/liraan/calciovero)
- [Issues](https://github.com/liraan/calciovero/issues)
- [Discussions](https://github.com/liraan/calciovero/discussions)
- [Contributing guide](CONTRIBUTING.md)
- [Foundations](doctrine/00-foundations.md)
- [Project structure](doctrine/STRUCTURE.md)
- [Discord](https://discord.gg/calciovero)
- [Ko-fi](https://ko-fi.com/liraan)
