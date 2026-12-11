<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/calcio-vero-logo-dark.svg">
  <img src="assets/calcio-vero-logo-light.svg" alt="Calcio Vero - Deep Simulator" width="360">
</picture>

**An observable, deterministic football simulation.**  
*No hidden ratings. No hidden dice. No opaque outcomes.*

[![Status: early prototype](https://img.shields.io/badge/status-early%20prototype-orange)](#project-status)
[![License: MIT or Apache-2.0](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)](#license-and-links)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange?logo=rust&logoColor=white)](#try-the-match-demo)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/liraan)

</div>

Calcio Vero is an early-stage project exploring how a football match can be simulated in a way that fans and developers can inspect and understand. It is **not a complete game**: the match engine is playable, while season systems and the desktop interface are still in development.

## Table of contents

- [Project status](#project-status)
- [Try the match demo](#try-the-match-demo)
- [Simulation philosophy](#simulation-philosophy)
  - [Three Planes](#three-planes)
  - [One player, one actor](#one-player-one-actor)
  - [Deterministic results](#deterministic-results)
- [Repository map](#repository-map)
- [For developers](#for-developers)
- [Contributing without code](#contributing-without-code)
- [License and links](#license-and-links)

## Project status

Calcio Vero is an **early prototype, not a complete game**. The table below describes the current scope.

| Area | Status |
| --- | --- |
| **Match engine (`L0-match/`)** | Friendly matches are playable and inspectable. |
| **Terminal view (`ds-demo`)** | A 2D debug view is available. |
| **Desktop GUI — Lavagna (`ds-gui-desktop`)** | Prototype in development; not yet a complete, fully connected game. |
| **Season systems (`L1-season/`)** | In development. |

## Try the match demo

![Terminal match view](assets/demo-2d.gif)

### Requirements

- Rust 1.85 or newer
- On Windows, Git Bash or WSL is recommended

### Get the code and run

```bash
git clone https://github.com/liraan/calciovero.git
cd calciovero

# Run the desktop prototype
cargo run --release -p ds-gui-desktop

# Run a match in the terminal
cargo run --release --bin ds-demo -- --seed 42 --tui
```

Useful options for exploring `ds-demo` include `--roster` (list available players and roles), `--why` (print causal explanations), `--speed 60` (change playback speed), `--step` (advance with Enter), and `--frame 30` (inspect a specific minute).

## Simulation philosophy

Calcio Vero separates what happens in a match from what can be observed and inferred.

### Three Planes

| Plane | Meaning |
| --- | --- |
| **Ground Truth** | The objective state of the match: players, ball, positions, and rules. |
| **Observation** | Information available through match events, statistics, and other observable outputs. |
| **Estimate** | What a manager infers from observations, including uncertainty. |

The manager’s understanding of a match comes from available information; it is not automatically the same as the full underlying state.

### One player, one actor

Each player acts as an individual decision-maker, responding to their position, role, profile, and situation. Tactical instructions shape tendencies and team structure, but do not dictate every action.

### Deterministic results

Given the same inputs and seed, a match produces the same sequence of events. This makes it easier to inspect incidents, compare tactical changes, and reproduce bugs.

## Repository map

```text
doctrine/    foundations, project vision, and architectural decisions
L0-match/    match simulation and related design material
L1-season/   season-level systems and management
tools/       supporting applications, demos, and development tools
context/     project notes, plans, and working practices
```

## For developers

Start with the project documentation:

- [`doctrine/00-foundations.md`](doctrine/00-foundations.md)
- [`doctrine/STRUCTURE.md`](doctrine/STRUCTURE.md)
- [`L0-match/README.md`](L0-match/README.md)
- [`L1-season/README.md`](L1-season/README.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md)

Run the workspace test suite with:

```bash
cargo test --workspace
```

## Contributing without code

You do not need to write Rust to help improve Calcio Vero:

- **Football observation:** report match moments that seem unrealistic, including the seed and match minute when available.
- **Profiles and balance:** help review or tune player profiles, team shapes, duels, and goalkeeping parameters in `L0-match/balance/`.
- **Rules and tactics:** help document or refine football rules, formations, and collective patterns.
- **Documentation and testing:** test scenarios, clarify documentation, and help with translations.
- **Development feedback:** share ideas and report issues through the project’s GitHub pages.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for contribution guidelines.

## License and links

- **Code:** dual-licensed under either the MIT License or Apache License, Version 2.0 ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)).
- **Assets and documentation:** licensed under CC BY-NC-SA 4.0 ([`LICENSE-ASSETS`](LICENSE-ASSETS)).
- **Trademarks:** "Calcio Vero," "Deep Simulator," and the project logo are project trademarks; licenses do not grant trademark rights.

All players, squads, and clubs are fictional.

- [Repository](https://github.com/liraan/calciovero)
- [Issues](https://github.com/liraan/calciovero/issues)
- [Discussions](https://github.com/liraan/calciovero/discussions)
- [Contributing guide](CONTRIBUTING.md)
- [Project vision](doctrine/VISION.md)
- [Project structure](doctrine/STRUCTURE.md)
- [Discord](https://discord.gg/calciovero)
- [Ko-fi](https://ko-fi.com/liraan)
