# Repository Structure

**Version:** 2.0
**Status:** active
**Last updated:** 2026-11-12

This document explains how the repository is organised, and the rules that keep it coherent as it grows. Read it before adding a file, revising a module, or proposing a change.

---

## 1. The Documentation Model

The spec is **layered and concentric**, from abstract to concrete:

```
Doctrine  →  Modules (L0–L3)  →  ADRs  →  Code
   │              │                 │
   │              │                 └── one decision, one file
   │              └── one subsystem, one file, at one level
   └── the non-negotiable rules that everything else obeys
```

| Layer | Lives in | Purpose | Changes how often |
|---|---|---|---|
| **Doctrine** | `doctrine/00-foundations.md` | Why the project exists, the Three Planes, the banned things, the concentric model | Rarely. Only through a doctrine ADR. |
| **Modules** | `L0-match/specs/`, then `L1-*/specs/`, `L2-*/specs/`, `L3-*/specs/` | How one subsystem works, at one level | Often. Each has its own revision history. |
| **ADRs** | `doctrine/adr/NNN-*.md` | Why one architectural decision was made | Never edited after acceptance. Superseded by a new ADR. |
| **Plugins** | a module of `ds-match/src/plugins/` with its card (`registry.rs`), behind `ds_match_api::MatchPlugin` (ADR-063) | A piece of code that extends the engine | Continuously, once the plugin system exists |
| **Code** | `L0-match/crates/`, `tools/` | The implementation | Continuously, once it exists. |

**Rule:** a module may *reference* the doctrine but may not *restate* it. If a module contradicts the doctrine, the module is wrong, not the doctrine.

---

## 2. The Concentric Levels

The specification is not a flat list of 25 modules. It is organised in **four concentric levels**. Each level expands the previous one without replacing it. Dependencies flow **inward**: a level N may depend on levels `< N`, never on `> N`, never laterally.

```
┌─────────────────────────────────────────────────────────────┐
│  L3 — META (moddable)                                       │
│  registry, packs, generator, editor, assets, ui, stats,     │
│  quality                                                    │
└──────────────────────────┬──────────────────────────────────┘
                           │ expands
┌──────────────────────────▼──────────────────────────────────┐
│  L2 — CAREER (living world)                                 │
│  tactics, market, finance, youth, scouting, psyche,         │
│  crowd, media, ai                                           │
└──────────────────────────┬──────────────────────────────────┘
                           │ expands
┌──────────────────────────▼──────────────────────────────────┐
│  L1 — SEASON (context)                                      │
│  season, world, roster                                      │
└──────────────────────────┬──────────────────────────────────┘
                           │ expands
┌──────────────────────────▼──────────────────────────────────┐
│  L0 — MATCH (core)                                          │
│  entities-minimal, match-engine, match-events, calculator,      │
│  orchestrator, match-output, save-minimal,                      │
│  context-modifiers, ground-truth                                │
└──────────────────────────┬──────────────────────────────────┘
                           │ grounded in
┌──────────────────────────▼──────────────────────────────────┐
│  00 — FOUNDATIONS (doctrine)                                │
│  Three Planes, no CA/PA, determinism, concentric structure  │
└─────────────────────────────────────────────────────────────┘
```

**What "the game runs" means at each level:**

- **L0:** you can play a friendly match, save it, reload it, get the same result.
- **L1:** you can play a league season. Standings, calendar, results.
- **L2:** you can play a career. Transfers, budgets, youth intake, tactics, psychology, fans.
- **L3:** the game is moddable. Registry, packs, generator, editor, UI themes.

**Rules:**

- A level N module may **read** the output of a level `< N` module.
- A level N module may **not** read the internals of a level `< N` module.
- A level N module may **not** depend on a level `> N` module.
- The `00-foundations` doctrine applies at all levels.
- The Three Planes apply at all levels.

---

## 3. Directory Layout

### The rule: the tree is the nest

The repository follows the same rule as the crates (ADR-041): **one
directory, one responsibility**, declared in one sentence in its
`README.md`. The concentric levels of §2 are the directory tree: the
doctrine at the centre, each level a ring that holds *everything* of that
level together (its specs, its design notes, its data, its code), and
dependencies that point inward only. A level N directory may read the
output of a level `< N` directory; never the reverse.

```
calciovero/
├── README.md  CONTRIBUTING.md  CHANGELOG.md  LICENSE*   only what GitHub and
├── Cargo.toml  Cargo.lock  rust-toolchain.toml          cargo need at the root
├── assets/                  the project's identity (logo), shown by the README
│
├── doctrine/                THE CENTRE: what every level obeys
│   ├── 00-foundations.md    the doctrine
│   ├── VISION.md            what the manager does, why they choose this game
│   ├── WORLD-MODEL.md       the map of everything that can exist in a match
│   ├── GLOSSARY.md  STRUCTURE.md  _index.md (the module map)
│   ├── PLUGIN_DEVELOPER_GUIDE.md  PLUGINS-WORLDS-READING-GUIDE.md
│   └── adr/                 one decision, one file (§5)
│
├── L0-match/                FIRST RING: two teams play one match
│   ├── specs/               the contract (L0.00 → L0.11)
│   ├── design/              the notes that implement it, and the code maps
│   ├── balance/             the declared parameters (`_source`, arbitrary until L3)
│   ├── reference/           real football measured from open data (not parameters)
│   ├── crates/              the engine, one responsibility per crate (below)
│   └── CHANGELOG-SIM.md     every change of simulation behaviour
│
├── L1-season/ L2-career/ L3-meta/    created with their first file (D3)
│
├── tools/                   crates that are tools, not the simulation
│   ├── ds-demo/             demonstrate a match (text, JSON, HTML); also the views' library the GUI uses (friendly choices, 2D projection, narrated ticks)
│   ├── ds-gui/              the desktop GUI (egui, ADR-055)
│   ├── ds-fixtures/         the demo and test squads
│   ├── ds-testkit/          the test contract (no dependency on any ds-* crate)
│   ├── ds-test-runner/      run the scenarios (`--check`)
│   └── ds-reference/        real football beside the engine (open data, per match)
│
└── context/                 OUTSIDE THE RINGS: how the work is done
    ├── STATE.md             the bookmark: where we are, the plan, the open items
    ├── RULES.md             how we work
    ├── IDEAS.md             what is not decided
    ├── plans/  captures/    the current task's plan, the record of the pauses
    └── scripts/             gates.sh, session.sh (start, close, capture)
```

`.githooks/`, `.github/` and `.woodpecker/` stay at the root: git and the
CI services look for them there.

### The engine crates (`L0-match/crates/`)

The dependency order is the reading order, from the inside out:

| Crate | Responsibility (ADR-041 §2) |
|---|---|
| `ds-core` | the primitives: ids, time, hash, deterministic geometry |
| `ds-model` | the identity of the world: Player, Squad, Pitch, Match |
| `ds-stats` | the observation: the events (Plane B), append-only. The match's statistics are the engine's (`MatchStatistics`, possession counted per tick) and the readers' (`ds-reference`), not this crate's (code audit B7) |
| `ds-calculator` | a formula from `balance/`, applied to a player and a situation |
| `ds-db` | the vault: the players' performances, derived by key, one door |
| `ds-orchestrator` | the decision: which actor, when, with which scene; the contact |
| `ds-match-api` | the contract of a match plugin: the eight phases of the tick, the plugin (ADR-063); its card is the shared one of `ds-plugin-api` |
| `ds-plugin-api` | the card of a plugin shared by the match and the season, and its one validator with the order by dependencies (ADR-113 §3, decision AQ); depends on no `ds-*` crate |
| `ds-match` | the engine: the core (the tick, the state, the events, the save) and its plugins in `src/plugins/` (ADR-063, `context/plans/PLUGINS.md`) |
| `ds-narrative` | the commentary: the events told as a story, after them; the engine does not depend on its texts (ADR-063) |

**L1, the season** (`L1-season/crates/`, ADR-113, ADR-114):

| Crate | Responsibility |
|---|---|
| `ds-season-api` | the contract of a season plugin: the five moments of a day, the plugin, its view of the season |
| `ds-season` | the core: a day at a time, the plugins in the validator's order, the events, the save with its manifest, `SEASON_VERSION` |
| `ds-world` | the world pack (`L1-season/world/v1/`, an editable folder; its format in `FORMAT.md`), its validator and export; the clubs |
| `ds-roster` | the squads of the clubs: identity, role, body |
| `ds-calendar` | the competitions and the calendar of the first series |
| `ds-coach` | every club's coach, an actor: the line-up and the plan |
| `ds-matchday` | the only plugin that calls the engine: the day's matches, side by side |
| `ds-standings` | the table |
| `ds-body` | fatigue and muscle damage between matches, and their recovery (may be switched off) |
| `ds-discipline` | cautions counted over the season, bans and who may not play (may be switched off) |
| `ds-week` | the session of each day of the microcycle and its load on the body (may be switched off) |
| `ds-career` | the career: a season with the human player as a club's coach, every module on; what the screens read and do, with no screen |

### Naming

**File naming:** `NN-kebab-case-name.md`, two-digit prefix, no Italian, no version in the filename. `04-match-engine.md`, not `Match Engine 04 (rev 1.1).md`. The filename is stable; the revision lives in the frontmatter.

**Crate naming:** every crate uses the `ds-` prefix (ADR-032). Rust module paths use an underscore: `ds_core::ids`, `ds_match::simulate`. The prefixes `pcfm-` and `fmr-` are historical and are not used in new files.

**Modules vs sub-modules:** a **module** is a `specs/` directory of a level (`L0-match/specs/`). A **sub-module** is a file inside it (`04-match-engine.md`). A sub-sub-module is a section (`##`) inside a file. The field `module_id` in the frontmatter is the stable identifier (`L0.04`); the field `cell` is historical and names the level directory. A **plugin** is code: a Rust crate with a `sheet.toml` (ADR-012), placed in the ring it extends.

### History lives in git

**Note (2026-11-12, maintainer).** Superseded documents are **deleted**, not archived: handoffs, reviews, reports, plans, earlier versions of the doctrine. They are recovered with `git log -- <path>` and `git show <commit>:<path>`. The tree holds what is current; `archive/` no longer exists. The four legacy Italian modules and the Prompt Master versions were never committed: there is nothing to recover.

### What appears later, and where

- `L1-season/`, `L2-career/`, `L3-meta/`: each with `specs/`, and `crates/` when it has code. The registry, packs, the generator, the editor and the calibration dashboards are L3; data-source compliance (`legal/`) goes with the module that imports data.
- **Rule for data:** example data only, never real licensed data. Real data stays outside the repository (foundations §5).

---

## 4. Module Frontmatter

Every module (and every sub-module) starts with:

```yaml
---
title: "L0.04 — Match Engine"
level: 0
cell: "L0-match"
module_id: "L0.04"
version: "1.2"
status: "ratified"          # draft | review | ratified | superseded
last_updated: "2026-10-25"
supersedes: null             # or "previous-version-id"
depends_on:
  - "00-foundations"
  - "L0.01"
  - "L0.02"
  - "L0.03"
  - "L0.10"
referenced_by:
  - "L0.05"
  - "L0.06"
  - "L0.08"
  - "L0.09"
  - "L1-season"
conforms_to: "00-foundations (v1.1)"
---
```

**Field reference:**

| Field | Meaning |
|---|---|
| `title` | Human-readable title, includes the module ID |
| `level` | 0, 1, 2, or 3 (see §2) |
| `cell` | The module directory name (`L0-match`, `L2-psyche`, ...). Historical field name; the meaning is "module directory". |
| `module_id` | `L{level}.{NN}` for sub-modules |
| `version` | Semver-ish: bump minor for clarifications, major for invariant changes |
| `status` | `draft` (being written) / `review` (ready for comments) / `ratified` (stable) / `superseded` (replaced) |
| `last_updated` | ISO date |
| `supersedes` | The ID of the version this replaces, or `null` |
| `depends_on` | Module IDs this module reads from |
| `referenced_by` | Module IDs that read from this module |
| `conforms_to` | The doctrine version this module obeys. **Means "verified against", not "compatible with".** |

**Version policy:** bump the minor version for clarifications, the major version for changes that affect downstream modules. A major bump requires an ADR if it changes an invariant.

**`conforms_to` policy:** the field records the doctrine version the module was **verified against**. It is not bumped automatically when the doctrine changes for clarifications. It is bumped only when the module is re-verified (which happens when an invariant changes). See `doctrine/_index.md` §"Doctrine compliance" for the rationale.

---

## 5. The ADR Process

An Architecture Decision Record is a short document that captures **one decision**, its context, the options considered, and the consequences. It is **immutable once accepted**: to change a decision, write a new ADR that supersedes the old one.

### Format

```markdown
# ADR-NNN — Title

- **Status:** proposed | accepted | rejected | superseded
- **Date:** YYYY-MM-DD
- **Supersedes:** ADR-XXX (if applicable)
- **Superseded by:** ADR-YYY (if applicable)
- **Blocks:** modules or code areas that cannot proceed until accepted

## Context
What is the problem? Why does it need a decision now?

## Options considered

### Option A — Name
- **Pro:** ...
- **Con:** ...

### Option B — Name
- **Pro:** ...
- **Con:** ...

## Decision
Which option was chosen, and why.

## Consequences
Easier / harder / locked in.

## Implementation notes
1. ...

## References
- ...
```

### Numbering

- `000-template.md` — the template
- `001` onwards — actual decisions
- Numbers are never reused. An ADR is never deleted.

### Open ADRs block code

If an ADR is `proposed` and touches an area, **no code may be written in that area until the ADR is accepted**. This is the rule that prevents the "we'll decide later" trap.

**This is the single source of truth for ADR status.** Other files (including `doctrine/_index.md`) show a derived view and defer to this table.

### Current ADR status

| ADR | Title | Status | Blocks |
|---|---|---|---|
| 001 | Language: Rust | ✅ accepted | — |
| 002 | Project name and scope | ⛔ superseded (by ADR-027) | — |
| 003 | Plane A enforcement | ✅ accepted | — (unblocked L0.04, L0.08, L0.10) |
| 004 | Panic strategy at FFI | ✅ accepted | — |
| 005 | Qt binding | ⛔ superseded by ADR-055 (amended by ADR-022) | — (unblocked L3-ui, pcfm-bridge; presentation primacy amended by ADR-022) |
| 006 | License | ✅ accepted | — (unblocked LICENSE.md, every Cargo.toml) |
| 007 | Canonical language | ✅ accepted | — (unblocked translations, language policy) |
| 008 | Provider integration is external | ✅ accepted | — (reclassified L2-ingest as external tool) |
| 012 | Plugins: The Brick Contract | ✅ accepted | Defines the plugin sheet, conflicts, narrative, cause traces, debug UI plugin view |
| 013 | Worlds: LOD, Manifest, and Local Determinism | ✅ accepted | Defines LOD, manifest, local determinism; revised pillar 1 of `00-foundations` |
| 014 | Mobile strategy | ⛔ superseded | By ADR-061. |
| 015 | v1.0 scope | ✅ accepted | v1.0 content reduction (20 roles, 10 formations, 5 nations, 3 active psyche axes) |
| 016 | v1.0 content selections | ✅ accepted | Resolves ADR-015: 3 axes, 20 roles (catalogue in L1-roster), 10 formations, 5 nations (real cities), 7 L2 modules (crowd/media to v1.1). |
| 017 | Roles are labels, not modifiers | ✅ accepted | Role catalogue in L1-roster; the engine is blind to roles |
| 018 | Defer crowd and media to v1.1 | ✅ accepted | Partially supersedes ADR-015: crowd and media ship in v1.1 |
| 019 | Match engine contract | ✅ accepted | Agent-first state in players, integer position, resolution as engine parameter, zone of influence as derived relation |
| 020 | Split the test runner from the demo tool | ✅ accepted | Split `pcfm-debug` into `pcfm-test-runner` (tests) and `pcfm-demo` (demo) |
| 021 | Referee is a non-physical perceptual agent | ✅ accepted | Supersedes ADR-019 D9: referee visible but not physical, perception drives decisions |
| 022 | Presentation strategy: TUI-first, GUI later | ✅ accepted | Amends ADR-005 (presentation primacy only); TUI is v1 primary, view model separation normative |
| 023 | Observed cause traces, not latent-derived causes | ⬜ superseded by ADR-024 | — |
| 024 | Remove `CauseTrace` at L0 | ✅ accepted | Supersedes ADR-023; removes the empty cause trace; R-01 fix |
| 025 | TUI board renderer for `pcfm-demo` | ✅ accepted | Short ADR for IDEA-INFRA-006 step 12 (board + events, no pitch); view model in `pcfm-demo` (D3), no engine change |
| 026 | Match boundaries and stoppage time | ✅ accepted | Two halves, separate clocks, fixed-point stoppage (no cap), `Half` field, `Option<ActorId>`, `L0-match/balance/stoppage_time.json`, SIM_VERSION 4→6 |
| 027 | Project rename: Calcio Vero / Deep Simulator | ✅ accepted | Supersedes ADR-002: name Calcio Vero, English handle Deep Simulator, attribution by Liraan, non-commercial declared; crate prefix stays pcfm-* |
| 028 | Dimension vs performance: the Plane A/B criterion, and three components | ✅ accepted | Supersedes its own first version ("observable in a match" was wrong: height needs a ruler, weight a scale, strength a dynamometer). A dimension is a property of the body (height, weight, foot, Plane B); a performance is what the player does (strength, passing, Plane A); a state is a condition of the moment. The manager reads an estimate in Plane C, never a true value. Engine split into custodian / calculator / orchestrator; no model value in a `.rs` without a derivation or a `L0-match/balance/` include; `GK_REACH_CM` removed |
| 029 | Keyed derivation for latents and noise | ✅ accepted | Same defect in two places: a value that belongs to a player (or an event) derived from a sequence, not from the player. Latents: hash(world_seed, player_id, characteristic), no match_id. Noise: hash(world_seed, match_id, tick, player_id, purpose). Corrects OI-53, decides OI-44; SIM_VERSION bump |
| 030 | Fatigue enters execution: one scalar, two mechanisms | ✅ accepted | Supersedes T3 ("selection + time, not execution"), which itself asked for an ADR if the quality effect returned. Fatigue is a **modulator** of execution (ADR-028 §6), a multiplicative factor with a floor. One scalar (the accumulator the engine holds), two mechanisms: physical slowness (acceleration, contact precision, duel force) and cognitive slowness (decision and perception delay, not a quality drop). The double-counting argument: three stages, three outcomes (movement = when you arrive, selection = how often you are chosen, execution = how precise the contact). `raw_influence` stays (selection, orphan code per OI-50). MD-40's execution delay is modelled as **time**, not a second `fatigue` term. Coefficients together in `L0-match/balance/`, no model value in a `.rs`. Scope: pass, shot, duel; save to be decided; control when it exists. Cognitive mechanism declared, not implemented (no producer, D3). |
| 031 | Feet: two performances, the label is derived | ✅ accepted | `left_foot` and `right_foot` are two Plane A performances, both catalogue terms; the label ("right-footed") is **derived** (`max`) and not stored, as L0.11 §7.5 already said. The propensity is the **gap** between the two values, no third term. The choice is the strong foot by default, with geometric exceptions declared and not implemented (`Removed-by: F.geometry`); **fatigue does not enter the choice** (ADR-030: it acts on the outcome), correcting L0.11 §7.5. Amends ADR-028 §1 (`preferred foot` is not a dimension) and L0.11 §4.6 (`left_foot`/`right_foot` are Plane A terms, `preferred_foot` leaves Plane B). `preferred_foot` removed from `Player`; `SIM_VERSION` checked, not promised (keyed derivation may leave the golden identical; the change would be a save schema change). Pass angle and geometry tracked (OI-64), not implemented |
| 032 | Crate prefix: `ds-*` | ✅ accepted | Amends ADR-027 § 46 (which deferred this decision). The three identities — name Calcio Vero, handle Deep Simulator, crate prefix `pcfm-*` — are one too many. The code follows the handle, because the code is in English (ADR-007). All ten crates go from `pcfm-*` to `ds-*`; `pcfm-*` survives in history (ADRs 001-031, `CHANGELOG-SIM`, `analysis/`, old commits), not in code. Refactor is a dedicated session, one crate per commit, `cargo test --workspace` green after each; `SIM_VERSION` unchanged (identifiers, not simulation). |
| 033 | Body heading and gaze are two things | ✅ accepted | Amends MD-34 (the collapse "orientamento = sguardo" is removed). `AgentState` gains `gaze: u16`; `heading` stays the direction of motion (F.7 step 9); the cone (`visible_to`, `perceived_ball`) reads `gaze`, not `heading`. At L0 the gaze is a declared default (the ball); L2 modulates. Resolves IDEA-PERCEPTION-002 (L0 part). `SIM_VERSION` bump when the field enters (implementation session). |
| 034 | Scanning: when and where the gaze turns | ✅ accepted | Specifies the behaviour L0.11 §7.7 already declares. The gaze turns towards the most salient of five relational candidates (ball, opponent nearest the ball, opponent nearest the player, receiving space, line), scored geometrically, ties by `PlayerId`. Marking beats the ball (declared cascade, not a weight). Characteristics modulate, do not choose: `vision` (re-scan interval), `concentration_level` (scan frequency, producer open), cognitive fatigue (latency, OI-70). `game_reading` is not in the rule (§7.7 assigns it to positioning). Latency N in `L0-match/balance/`. No die. `SIM_VERSION` bump when the rule enters the code. |
| 035 | No dice in simulation: outcomes emerge from local transitions | ✅ accepted | No die in simulation paths. Outcomes emerge from local transitions of the actors, composed geometrically. Derivation from a key is not a die. The global decider does not exist. Blocks OI-50 (migration of the seven `resolve_*`) and OI-44 (keyed noise). |
| 036 | Gestures are relational: a lens, not a constraint | ✅ accepted | Adds a design pillar to `00-foundations` (v3.0, §2 pillar 11). A gesture tends to be made for or against someone: a lens for the discussion, not a constraint. Characteristics stay the actor's; the relation is added, not substituted (§5). Read from the actor's point of view (MD-43). States stay individual. Absorbs IDEA-DESIGN-001. Applied when a gesture is touched, not a mandate to refactor (D7, D3). |
| 037 | The contact of the shot: foot, posture, point of impact | ✅ accepted | The shot's direction emerges from the contact: the foot used (ADR-031 `left_foot`/`right_foot`, the consumer §4 waited for), the posture (derived from `heading`/`gaze` in `AgentState.spatial`, no new field), the point of impact (derived from foot, posture, ball height). `ShotContext` gains `heading`/`gaze` (propagated from `state.rs:504`). `lateral_sign` (shooter's position) and the `difficulty > 50` threshold are replaced. `Custodian` becomes exhaustive over `Characteristic` (a future variant breaks compilation, not a silent 0.0). `SIM_VERSION` checked, `L0-match/balance/shot.json` for the contact scales. Closes OI-79; unblocks Plan E step 1. |
| 038 | Deployment boundary: desktop now, ARM possible | ✅ accepted | The simulation path is platform-free (no `std::fs/net/thread/process/env/os/path`, no `tokio/rayon/async-std/smol`), the entry point is pure (no I/O in the match), the public API carries no platform type. Three properties, one gate (B9). `00-foundations` §6 stays (desktop v1.0): the ADR keeps the ARM port possible, does not commit to it. Not `no_std`, not a feature-flag system, not a profile. |
| 039 | The shape of a gesture: read, choose, contact, band | ✅ accepted | Every gesture on the pitch has four steps: **read** (cognitive: what the actor perceives and understands, relational per ADR-036), **choose** (the actor's decision; the aim is the product, not an input), **contact** (geometric: foot, posture, impact, ADR-037), **band** (the characteristic of the gesture's family sets the deviation, no die, IDEA-PM-006). The form is of every gesture, not of the shot; ADR-037 is narrowed to step 3 for the shot. The cognitive family enters with the choice (L0.11 §7.4 note 2026-11-08). First landing: F.6-cog (`choose_action` reads the four cognitive latents), then the shot (contact + band) after F.6. Pass, duel, save follow each with its own OI. |
| 040 | The geometry of the choice is salience, not probability | ✅ accepted | The choice's geometric term measures the strength of the signal (pass: freedom x line x distance; shot: distance x goal_cone; duel: proximity x ball_contested), not the probability of success; the outcome is the band's job (ADR-039 step 4). Fixes OI-86, cites OI-88/89/90. |
| 041 | One crate, one responsibility: the vault, the orchestrator, the engine | ✅ accepted | Each crate has one reason to change, declared in one sentence. `pcfm-hidden` splits: the vault (a type and a door, `value()` for the calculator, `set()` for the editor), the derivation (`from_key` in `pcfm-db`), the orchestrator (`resolve_choice`, `resolve_latency` in a new `pcfm-orchestrator`). The execution splits: the contact (the actor's) goes with the orchestrator, the effect (the world's) stays in `pcfm-match`. The carrier is state (ADR-019 deferred 3), not a consequence of the decision. Amends ADR-003 and ADR-028 §5. `pcfm-match` stays declared multi-responsibility (separate OI). |
| 042 | The duel: read, choose, contact, band. The last die goes. | ✅ accepted | The duel is a gesture, not a bet: it returns to the carrier's scene as a choice (ADR-040 salience: proximity x ball_contested), the contact (posture, point of impact, ball height) decides the winner deterministically, the foul is the band's outcome (Law 12, OI-48). `aerial` is split into `heading` + `height_cm` + `explosive_force`. The last die (`next_unit` in `resolve_duel`, six tests) and `Streams.duel` are removed. Depends on OI-92 (catalogue: `dribbling`, `heading`). Behaviour change: the duel is reachable in a match again, `SIM_VERSION` bump. **Amended 2026-11-13:** both sides choose (the defender how to go in: standing, slide, jockey; the carrier how to answer), four outcomes (kept, won, loose, foul), the foul's geometric facts read by Law 12 (free kick, penalty, yellow, red, advantage), the new roots (`maximal_force`, `body_control`, `dribbling`, `aggressiveness`, `emotional_control`). |
| 043 | The actor decides: `Actor::decide` replaces `MatchState::decide` | ✅ accepted | The engine never decides who acts and what he does: the actor decides, the engine provides the scene (`PerceivedScene`, Plane B) and applies the outcome. The defect IDEA-DESIGN-013 names: `MatchState::decide()` is a method of the engine. After the split of `pcfm-hidden` (ADR-041 §2), `Actor::decide(scene, tick)` lives in `ds-orchestrator` and `MatchState` keeps only `apply` and the storage of the latency. R.1-latency (`c3c0b7f`) split `tick` from `decide`; this ADR completes the split moving `decide` out of the engine. `SIM_VERSION` bump at the implementation commit; a test asserts `MatchState` has no `resolve_choice` call site. Blocks A.1-actor (Plan). |
| 044 | The chain: characteristics generate relations, relations generate acts | ✅ accepted | Specifies pillar 11 (ADR-036): the lens is for design, the chain is the requirement for verification. No exception: the failed act, the omission, the goalkeeper, the ball answer the same chain (the ball with a shorter form: physical properties -> relations -> effects). Characteristics (actors, latent, derived) and physical properties (ball, surface, declared data) are two words, not one. The ball's properties leave the hardcoded constants for a separate module read by the calculator; the physics stays integer (foundations §4, L0.11 §4.10, golden_l0 OI-58). The surface is a term with properties: T5's "the pitch is only geometry" is restricted (the condition stays out, the stable properties are a term). The latency is the chain's duration, and the duration is in the relation: R.1-latency has the wrong shape. No code, no SIM_VERSION bump. |
| 045 | The goalkeeper is an actor, not a threshold | ✅ accepted | The goalkeeper is an actor (ADR-043), with the four steps of ADR-039: read (trajectory, shooter, goal, opponents), choose (stay, dive, come out — geometric salience, ADR-040), contact (the dive and the catch, OI-62), band (goalkeeping deviates less). The tick is only time: the keeper enters through the shot, not through `pick_from_space`; two chains meet at the crossing point, one outcome for the relation. The catalogue (OI-92) is the condition, not the work: `goalkeeping` enters with the keeper, not before (D3). `resolve_save` stops being the whole gesture and becomes contact + band. Zero code, `SIM_VERSION` unchanged. |
| 046 | The shot and the keeper meet at a point, not in a comparison | ✅ accepted | The shot is a direction + force + contact height, not a point; the keeper reads a trajectory (before the shot and during the flight), not an arrival point; the outcome is a meeting of two chains, not a comparison of two scalars. Six conclusions approved 2026-11-11. Three code claims verified: `ShotContext.to` is the fixed goal centre; `resolve_save` is a threshold (`offset_cm < goalkeeping * reach_cm`, `point` not read); the keeper enters only at the crossing (`check_shot_crossing` after `advance_ball`, `GK_ANCHOR_CM`). Blocks OI-81 (the cantiere starts from this shape), OI-88, OI-62. No code, no `SIM_VERSION` bump. |
| 047 | The choice is recognition, not weighing | ✅ accepted | The actor does not weigh the options during the match: he recognises the phrases his repertoire makes available in the scene (the instinct is a derivative of training, not the absence of thought). Recognition lives in the read (which phrases are available, keeper included), weighing in the choose (which phrase he plays). The repertoire is the form of the cognitive latents, not a new latent; at L0 the derivation input does not change, at L1 the training modulates the latents and the repertoire follows. Blocks OI-88 and OI-81. No code, no `SIM_VERSION` bump. |
| 048 | The ball can be deflected, and the deflection has a cause | ✅ accepted | Three causes: static obstacle (post, crossbar), actor's contact (the keeper's hand, the defender on the line), surface (the ground). Each one is a relation; the deflection is an effect of a relation with a cause, not a draw (ADR-035). The properties (ball, obstacles, surface) are declared data, not latents: a second door, declared (ADR-044 §3). The formula lives in the calculator, integer (ADR-044 §5, ADR-028 §3); a physics crate would duplicate it (D7). `BALL_*` hardcoded moves to `L0-match/balance/` (foundations §5); `FLIGHT_TICKS` fixed becomes a computed expiry. Closes OI-52 ("Removed-by: never" was wrong). Unblocks OI-81-step-c: a read of a trajectory that can change is a read. No code, no `SIM_VERSION` bump. |
| 049 | The off-ball act is the player's | ✅ accepted | Every player, the goalkeeper included,, with or without the ball, chooses his own act at his own pace from what he perceives (hold his place, press, challenge in reach, go to a loose ball); the engine applies, it no longer picks the nearest player. |
| 050 | The carrier reads what an option brings | ✅ accepted | ADR-040 amended: the pass's salience reads its progression towards the goal, weighted by the carrier's appetite for risk (less under pressure); the shot's distance factor no longer falls to zero at 25 m. |
| 051 | Every act has its roots, and you can see them | ✅ accepted | Every act on the pitch is in a catalogue (`L0-match/design/ACTIONS.md`); every quantity of an act reads its actor's characteristics (constants only as references); every change comes with a twin test that shows the difference; characteristics enter with their first consumer (amends L0.11). |
| 052 | Every player thinks: the choice is his own imagined football | ✅ accepted | A player recognises his options, imagines what each would lead to from his own perception (the same physics and Laws, his limits by cause), and judges the outcomes with one measure (nearer to scoring, nearer to conceding); the cognitive characteristics (vision, game reading, anticipation, decision making, risk, creativity, concentration) are the quality of that thought. The per-option weights are removed; statistics are the test, not the target. Amends ADR-040, ADR-050, ADR-049. |
| 053 | The ball is touched, not carried | ✅ accepted | The carrier plays the ball ahead and meets it again: the touch weighed by the ground friction to come back to his foot after a period from his speed and `dribbling`; between touches it rolls on its own, he plays it only at his foot, and a defender who reaches it then wins it with nobody to answer. Amends ADR-042. |
| 054 | The shot is a spread, and the contact chooses where in it | ✅ accepted | The miss is a width (the engine's angle, its base from a measured source) and the contact, the phase of the shooter's stride when his foot meets the ball, chooses where in it the ball goes: late it runs away and rises, early it is pulled across and kept low. The shooter knows the width as he reads it, not the side. Amends ADR-046, ADR-051. |
| 055 | The GUI is egui, behind the view model | ✅ accepted | Supersedes ADR-005: the GUI is `egui`/`eframe` in `tools/ds-gui`, pure Rust, built now beside the TUI (amends ADR-022 §1-2); it reads only the projection of Plane B (and C at L2) and sends back only the manager's choices (ADR-022 §3 unchanged); colours in `theme.json`; two families of screens, one per clock; the why on screen. |
| 056 | Every choice has a when | ✅ accepted | Beside his options now the carrier weighs keeping the ball and playing at his next decision: he imagines that moment from the motion he sees, judges it with the same thought, and it is worth what he keeps (pressure against his shield) times how far he trusts his foresight (game reading); he waits only for what he would recognise. Amends ADR-052. |
| 057 | Every characteristic can be read back from real football | ✅ accepted | Every characteristic is consumed, recognisable on its own (its twin test proves it can be told apart) and read back from real football with a declared source and uncertainty (measured, counted, judged), in a table in `CHARACTERISTICS-AND-ABILITIES.md` §8; the way back is a Plane C estimate; real data, names and images only from user packs. Step 10 of L0-CLOSE closes on it. Amends ADR-051. |
| 058 | The ball is received where it arrives | ✅ accepted | The reception happens where the ball reaches a player, never at a fixed time; its difficulty is born at the arrival, (ball speed / the kick's reference speed + the pressure of the nearest opponent within a slide's reach) / 2, against first_touch; a pass nobody reaches is lost and the ball is anyone's, a pass on its way included. Amends ADR-051 and ADR-053. |
| 059 | The coach speaks during the match | ✅ accepted | In-match instructions (phase shapes, transition choices, quick and individual instructions) are inputs to the match with their tick, recorded and replayed; they take effect at the next tick and set the coach's intention read by each player's thought, never his characteristics; adherence from discipline and reading, no dice; the cost is caused (fatigue, space behind); the evaluation comes from the staff. Amends ADR-019. After ADR-058. |
| 060 | The season is true, the career builds | ✅ accepted | The line between L1 and L2: L1 holds what a season needs to be true even for a manager who only picks his eleven (every match by the engine, fatigue, injuries, cards, the calendar and the rules, every coach's match-day choices, training as recovery and preparation, the world and the roster as data); L2 holds what lets someone build (market, contracts, scouting, youth, development, finances, board, facilities, staff as actors, dressing room, press, supporters, tactics over time, the living world, `L2-manager` with the private life, caused effects only). v1 is Italy only: three tiers and the cup in the real format, held as data; the fourth tier generated; fictional names, real cities. Amends ADR-016 (D4, D5) and ADR-047. |
| 061 | Android is the same game | ✅ accepted | Android is a target after the desktop (iOS not planned): the same egui GUI behind the view model, with a phone layout of its own; the plugins of ADR-012 and the LOD of ADR-013 as on the desktop, so the Android build is distributed outside Google Play (its policy forbids native code downloaded from elsewhere); data packs declare resolution variants, and a high-resolution-only pack gets a reduced copy at install; the golden must pass on ARM64 first. Supersedes ADR-014; amends ADR-012. |
| 062 | What a player sees is not exact | ✅ accepted | Every player perceives positions and flights with a deterministic error (foundations §4): larger with the distance and the angle from his gaze, smaller with vision, widened by tired concentration, depth read worse than side; the direction from the geometry of the view. The size is read from a source before any value enters balance/ (Oudejans 2000, Helsen 2006, the flash-lag and egocentric-distance literature). Amends ADR-034 and ADR-052. |
| 063 | The match split into plugins | ✅ accepted | The match core (clock, observable state, plugin registry, events, record and replay); eight tick phases as a contract (perceive, decide off the ball, decide on the ball, act, move, resolve contacts, referee, record); the public crate `ds-match-api`; eleven mandatory plugins and three optional; identical goldens at every step. Closes OI-94. Amends ADR-041 and ADR-012. |
| 064 | The choice at the reception | ✅ accepted (delegated) | Before his touch the receiver chooses between controlling and playing first time, with the same thought as the carrier and no new number. Amends ADR-058. Opened by OI-118; DD-3, to be reviewed by the maintainer. |
| 065 | The match record is a contract | ✅ accepted (delegated) | A finished match saves its tick record, packed (save schema v3, optional); the record's own format version apart from `SIM_VERSION`, new fields only optional; the event → animation table with a fallback pose; the physics in the header; the engine never changes for a view. Decision U; DD-6, to be reviewed by the maintainer. |
| 066 | The knock that forces a substitution | ✅ accepted (delegated) | A foul's contact, its approach speed weighed by the body (0.5 + injury_proneness), at or over a grade-2 threshold: the man leaves at the stoppage, replaced or carried off (Law 3); no die. Closes OI-110. Decision Y; DD-8, to be reviewed by the maintainer. |
| 067 | The starting state of each player | ✅ accepted (delegated) | Physical and cognitive freshness, condition and muscle damage as inputs of the match, each read by a consumer the engine already has. Decision AB; DD-9, to be reviewed by the maintainer. |
| 068 | The channels from the bench | ✅ accepted (delegated) | Voice, gesture and pause as the ways an instruction reaches the players; water breaks as a rule of the competition; a recommended module. Supersedes ADR-059 §2. Decision AP; DD-10, to be reviewed by the maintainer. |
| 069 | The small steps | ✅ accepted (delegated) | Bodies and ball at 50 steps a second in hundredths of a centimetre, decisions at 10; no new number. Decision BJ; DD-11, to be reviewed by the maintainer. |
| 070 | The orders in the choice | ✅ accepted (delegated) | Team orders and tasks enter the player's choice through his discipline; the run waits on the last defender's shoulder. DD-12, to be reviewed by the maintainer. |
| 071 | The place without the ball | ✅ accepted (delegated) | The shape is the role's zone; within it a man chooses the space worth most to his side, by the measure of ADR-052. DD-13, to be reviewed by the maintainer. |
| 072 | One act, one event: the cross is a pass | ✅ accepted | A cross is a pass with a target and a foot, not a second event: `tell_cross` becomes `compute_cross` (a qualifier, no emission), `TrajectoryKind::Pass` carries `cross` and `foot`, `classify` writes `"cross"` on every `Pass` and `"foot"` only when it is one, `ds-narrative` says "crosses"; `EventType::Cross` stays in the enum, deprecated, not emitted. `SIM_VERSION` 153, golden regenerated. Amends ADR-051 and ADR-065. |
| 073 | The call on a loose ball (strato 3, first piece) | ? accepted (delegated) | Layer 3: understanding per pair; on a loose ball whoever knows the teammate going for it leaves it to him and holds his place. SIM 155. |
| 074 | Complementary movements (strato 3, second piece) | ? accepted (delegated) | Layer 3: with a teammate on the ball, whoever knows his teammates also weights where they are going. SIM 156. |
| 075 | The offside line is read with an error (OI-98) | ? accepted (delegated) | OI-98: the offside line is no longer read perfectly. SIM 158. |
| 076 | Shot height is a choice (OI-100, radice rimasta) | ? accepted (delegated) | OI-100: the shot is no longer always low. SIM 159. |
| 077 | The second man on aerial balls (OI-102) | ? accepted (delegated) | OI-102: on high balls the second man contests too. SIM 160. |
| 078 | The keeper's depth is read, not fixed (10d) | ? accepted (delegated) | 10d: the goalkeeper's depth is his reading of the game. SIM 161. |
| 079 | The opponents' lines and the space between them | ? accepted (delegated) | The three opposing lines and the spaces between them enter the value of the pass and of the off-ball place. SIM 162. |
| 080 | The dead ball and the kicker | ? accepted (delegated) | The dead ball enters perception: nobody presses the taker, and the kick goes to the right role and foot. SIM 163. |
| 081 | The second man on every high ball (OI-102) | ✅ accepted (2026-11-20) | DD-19: maintainer's choice C — every high ball, both sides, the second man only if he can get there with the existing run and reading, no new number. SIM 164; ADR-077 §Decision amended. |
| 082 | The ball that lies in the box (OI-126) | ✅ accepted (2026-11-20) | DD-22: choice A — the loose ball belongs to whoever reads he can reach it, with existing perception and reach, no new number; implementation after OI-100's corners ADR. |
| 083 | One ball, always physical (OI-127) | ✅ accepted (2026-11-20) | DD-23: fix the ball first — it rolls and bounces, players' bodies move it; `Loose` does not zero velocity. SIM 166. |
| 084 | The possession is the movement (OI-128) | ✅ accepted (2026-11-20) | DD-24: possession is the player's act with his abilities — movement towards the ball includes control; amends the diagnosis of 082 and 083. SIM 167. |
| 085 | One repertoire, every gesture distinguished (OI-129) | ✅ accepted (2026-11-20) | DD-25: complete and open technical repertoire, one gesture per row with the LUNA filter (finger that changes, moon that stays), take census first and add afterwards, no event with its own rule. |
| 086 | Il controllo sotto pressione (OI-132) | ✅ accepted (2026-11-20) | DD-26: the duel method applies to every act as an analysis criterion, not as architecture; pressure puts control to the test with `resolve_duel`. SIM 170. |
| 087 | Il tiro non diventa preciso perché è vicino (OI-100) | ✅ accepted (2026-11-20) | DD-27: under 11 m the shot's spread remains the one measured at 11 m; aiming stays with the kicker, contact does not. SIM 171. |
| 088 | Chi corre a una ripresa si ferma sulla palla (DD-28) | ✅ accepted (2026-11-20) | DD-28: whoever is sent to a restart's spot brakes to arrive, whoever contests a live ball stays at full speed; from 173 the braking expires within a body radius (45 cm), not on the spot. SIM 172-173. |
| 089 | Anche il portatore frena sul proprio pallone (DD-29) | ✅ accepted (2026-11-20) | DD-29: 088's braking applies also to the carrier returning to the ball with an expired touch, in open play; same formula, no new number. SIM 174. |
| 090 | Chi contesta corre come nella partita vera (DD-30) | ✅ accepted (2026-11-21) | DD-30: contests run at 75/90 of the declared profile, derived from `match_profile`/`effort_ref`; no new number, choice and winner unchanged. SIM 175. |
| 091 | Il posto scelto continua a guidare chi è senza palla (DD-32) | ✅ accepted (delegated, 2026-11-21) | DD-32: the read place persists during the ball's flight, a reread within one body does not change it, fatigue discounts distant space and arrival brakes at one body from the place (goalkeeper excluded). SIM 176. |
| 092 | Il primo tocco è del ricevitore (DD-33) | ✅ accepted (delegated, 2026-11-21) | DD-33: the first control follows the receiver's run when he runs against the pass; no new number, ADR-058 §5 implemented. SIM 177. |
| 093 | L'uomo più veloce della palla se la porta con sé (DD-34) | ✅ accepted (delegated, 2026-11-21) | DD-34: extends SIM 177 — the first touch follows the run even if the man is faster than the rolling remainder (`spill < pace`); comparison of two already-read speeds, carrier-gap beyond 500 cm zeroed on seed 42. SIM 178. |
| 094 | Il passaggio filtrante è una lettura, non una geometria (DD-35) | ✅ accepted (delegated, 2026-11-21) | DD-35: the through ball's meeting point uses the teammate's seen stride, weighted by understanding and the carrier's reading; `goes_for_loose_ball`'s instinctive rank 0 restored. SIM 179. |
| 095 | Il bersaglio della pressione è l'uomo, non il pallone (DD-36) | ✅ accepted (delegated, 2026-11-21) | DD-36: `Press` targets the carrier and the body takes the goal-side flank with `goal_side_of` and `mark_gap_cm` already from `Mark`; no new number. SIM 181. |
| 096 | Il portiere cambia il valore del tiro, non la vista della porta (DD-38) | ✅ accepted (delegated, 2026-11-21) | DD-38: shot visibility is `goal_cone(pos, goal)`; the goalkeeper's cover stays in the value (`chance`/`geometric`) and the `keeper_visibility` helper is deleted. SIM 182. |
| 097 | Il tocco che non ha raggiunto torna sotto il piede (DD-39) | ✅ accepted (delegated, 2026-11-21) | DD-39: after two periods of a touch played forward and never reached, `under_foot` brings it back under the foot; the carrier frozen 979 ticks on seed 42 starts moving again. SIM 182. |

| 098 | La squadra che ha segnato va alla porta (DD-40) | ✅ accepted (delegated, 2026-11-21) | DD-40: after the goal the scoring team runs to the gap's point for half the declared stoppage, then rejoins the block; no new number, engine and SIM 183. |
| 099 | Il riconoscimento chiude OI-96 (DD-41) | ✅ accepted (delegated, 2026-11-21) | DD-41, form B: the thought phrase becomes available one tick later in the player's reading, before the argmax; the orchestrator owns recognition state, the engine applies `offball_due`. SIM 184, OI-96 closed. |
| 100 | Il pericolo è il valore dell'attore (DD-42) | ✅ accepted (delegated, 2026-11-22) | DD-42: `threats` e `reaches` passano da `TeamView` all'orchestratore; il motore fornisce i fatti, l'attore possiede il valore. Aritmetica e golden identici, SIM 185. |
| 101 | Il passaggio vale la scelta che il compagno avrà (DD-43) | ✅ accepted (delegated, 2026-11-22) | DD-43: OI-116 (A), the pass is worth at least the receiver's best option where it arrives, a single level of `pass_candidates`; no new number. SIM 186. |
| 102 | Vincere il pallone non assolve la pressione (DD-44) | ✅ accepted (delegated, 2026-11-22) | DD-44: OI-114, ADR-042's band with threshold derived from 6.6% of StatsBomb pressures (675 milli) makes even a contact won by the defender a foul. SIM 186. |
| 104 | La presa del portiere non è una parata (DD-46) | ✅ accepted (delegated, 2026-11-22) | DD-46: `ds-reference`'s count excludes `Save`s with `claim: true`; no engine event or number changed, no SIM bump. |
| 105 | Il tiratore legge il proprio nervosismo (DD-47) | ✅ accepted (delegated, 2026-11-22) | DD-47: ADR-057's `2(1 - composure)` factor modulates the shooter's expected error when choosing, not only when kicking; no new number. SIM 187. |
| 106 | Il colpo di testa in area è letto come un tiro (DD-48) | ✅ accepted (delegated, 2026-11-22) | DD-48: the aerial winner in the box reads the header as a shot and resolves it with `resolve_shot` `is_header=true`; error from heading, no foot/run/stride/gait, no new number. SIM 188. |
| 108 | Il compagno è conosciuto quanto ci si fida di lui (DD-50) | ✅ accepted (delegated, 2026-11-22) | DD-50: the passer believes a teammate's first touch and aerial value by understanding × game reading, the rest an average man; same trust as the believed stride (SIM 179), no new number. SIM 190. |
| 109 | Il pericolo che lasciano i compagni più vicini (DD-51) | ✅ accepted (delegated, 2026-11-23) | DD-51: pressing and marking are worth the share of danger that nearer teammates leave, Π(1 − in_time), instead of rank 1 / reading×0.5 / 0; no new number. SIM 191. |
| 110 | Sul passaggio ognuno legge il gioco che arriva (DD-52) | ✅ accepted (delegated, 2026-11-23) | On a pass in flight whoever sees the man it is going to reads the game that arrives: defenders squeeze, mark, cover; teammates make themselves available or attack depth; whoever goes for the ball goes first. Gaze memory holds the seen run and whoever remembers a man imagines him continuing (for trust_ticks); the last line during the pass is read where the defenders take it. Fixed OFFSIDE_PERCEPTION_ERROR_CM 2000 → 200 (the comment said ~2 m). SIM 192. |
| 111 | Il corpo e l'errore: lo scatto vero, la frenata, il lancio lungo (DD-53) | ✅ accepted (delegated, 2026-11-23) | DD-53: interception with velocity towards the point; acceleration from the match acceleration-speed profile (Alonso-Callejo et al. 2022); whoever runs to a point brakes, the tackle enters at speed; the passer knows his loft's length; Law 12, clear chance in the box while playing the ball = yellow. SIM 194. |
| 112 | Il caveau resta chiuso: il motore chiede letture, non caratteristiche (DD-56) | ✅ accepted (delegated, 2026-11-23) | DD-56: `latents_for` private; the engine asks the actor for its readings (`strong_foot`, `believed_run_pace`, `choose_closed_place`, `offside_line_misread_cm`, `wall_cover_cm`, `contact_force_milli`); a plugin reads a characteristic only via `World` and if its sheet declares it; structural `anti_leak` test. Identical golden. |
| 113 | Il contratto della stagione: il nucleo, i cinque momenti, la scheda condivisa (DD-64) | ✅ accepted (delegated, 2026-11-24) | L1 step 1: `ds-season` advances one day at a time and calls plugins at five moments (`DayStarted`, `BeforeMatches`, `AfterMatch`, `DayEnded`, `SeasonEnded`); `ds-season-api` twin of `ds-match-api`; one sheet and one validator in `ds-plugin-api` (core/recommended/optional tier, cost, optional readings); order by dependencies; only Matchday calls the engine, pure per-match seed; the day's matches in parallel, effects in order; `SEASON_VERSION`; save with manifest; SQLite only behind `ds-db`; small golden at every commit. |
| 114 | Un attore di ogni tipo, i ruoli come dati: l'allenatore sceglie l'undici (DD-66) | ✅ accepted (delegated, 2026-11-24) | L1 step 5, first ring: the coach is an actor like the player (characteristics in the vault, abilities as formulas, choice in `ds-orchestrator`); the eleven by best estimate per role (adaptation = first how much he lacks against the role profile, then how much he exceeds it; estimates of his own players are tight); block and width from the idea of the game as an ADR-059 instruction; roles as data, first `coach`; `LineupAnnounced`. |
| 115 | Il portiere è letto nel suo tick (DD-95) | ✅ accepted (delegated, 2026-11-27) | DD-95: T10, `move_bodies` runs before `check_shot_crossing`; the save uses the body of the same tick. No new number, reach or choice; guard on the order of the two phases. SIM 223. |
| 116 | La verità è un fascicolo di fonti, non un fornitore (DD-96) | ✅ accepted (delegated, 2026-11-27); **amended 2026-11-29 by DD-121** | DD-96: `bundle.json` declares the real sources; the real-match + LUNA filter forbids a team total as truth and requires provenance and licence. DD-121: no source is absolute truth; the range is the union of intervals and `cop` is diagnostic, not a diktat; no engine change. `ds-reference bundle` flattens the dossier, `compare` reads `comparable` and `note` with fallback. |
| 117 | L'aria va a chi ci arriva (DD-97) | ✅ accepted (maintainer's decision, 2026-11-27) | DD-97: amends ADR-042 §3 for aerial contact only: within reach he beats a shoulder-to-shoulder contender, then whoever reaches the ball in the earliest step, then `aerial_force` on equal arrival. No new number, option or gesture. SIM 224. |
| 118 | Le punte aspettano sulla linea (DD-98) | ✅ accepted (delegated, 2026-11-27) | DD-98: T23, with the ball each striker waits on the penultimate opponent's line, short by the same margin as the run, without instruction and without a pass gate; ADR-070 remains for whoever is drawn further back. No new number, option or gesture. SIM 225. |
| 119 | La rimessa si lancia (DD-99) | ✅ accepted (delegated, 2026-11-27) | DD-99: T17, the throw-in taker chooses the teammate but throws with his hands and cannot score directly (Laws 15 and 10); no new number, option or gesture. SIM 226. The indirect free kick is closed by ADR-122. |
| 120 | Il cartellino dice perché è rosso (DD-100) | ✅ accepted (delegated, 2026-11-28) | DD-100: T22, the red carries `second_yellow`; season discipline keeps deducing it, no new number or event. SIM 227. |
| 121 | I guanti passano all'espulsione (DD-101) | ✅ accepted (delegated, 2026-11-28) | DD-101: T22/S8, the goalkeeper sent off during play passes the gloves immediately to the teammate closest to his own goal (Law 3); no new number, event or gesture. SIM 228. |
| 122 | Il retropassaggio preso con le mani è punito (DD-102) | ✅ accepted (delegated, 2026-11-28) | DD-102: T22/T17, Law 12, indirect free kick from the point of contact (from the area line if inside); Law 10, the taker's goal does not count without another touch; no new card, number or event. SIM 229. |
| 123 | La spazzata legge i guanti, non lo slot (DD-103) | ✅ accepted (delegated, 2026-11-28) | DD-103: T22, `play_clearance` excludes from pressure the current goalkeeper (`spatial.goalkeeper`), not the first in the squad (Law 3); no new number, option or event. SIM 230. |
| 124 | La palla morta si calcia, non si conduce (DD-104) | ✅ accepted (delegated, 2026-11-28) | DD-104: T17, `dead_ball` in the taker's scene removes carry, waiting and `Shift`; the fallback is the long kick already declared in `kick.json`. SIM 231. |
| 125 | The day that breaks the muscle (DD-124) | ✅ accepted (delegated, 2026-11-30) | DD-124: L1 ring 4, the injury between matches when the day's damage, weighed by `injury_proneness` as the knock, reaches `muscle_limit`; days out from the consensus severity classes; the threshold stays unset (injury off) until the source is verified. No SIM. |
| 126 | The tackle moves the ball (DD-125) | ✅ accepted (delegated, 2026-11-30) | DD-125: a ground tackle won strikes the ball along the defender's line at the sourced loose speed instead of handing it to him; who has it is who gets there first; amends ADR-042 §3 |
| 127 | The coach changes what he sees (DD-126) | ✅ accepted (delegated, 2026-11-30) | DD-126: L1 ring 5, the squad carries its coach; he reads his men's fatigue rounded by his `coach_reading` root (no die) and breaks a tie by the yellow card; the minute stays the real coaches' table |
| 128 | The coach names the takers (DD-127) | ✅ accepted (delegated, 2026-11-30) | DD-127: L1 ring 6, the squad carries its penalty order, corner and free-kick takers, named by the coach before the match from the set-piece quality as his `coach_reading` reads it; the named man takes it if on the pitch |
| 129 | The agenda (DD-129) | ✅ accepted (delegated, 2026-12-01) | DD-129: L1 ring 7, `Career::agenda` reads the season's events (plane B): the open decisions with their deadline (today the line-up, with the assistant's proposal and why each man is left out), the club's news since its last match; `run_until` lets time run until a deadline or news he chose to stop for; no number added |
| 130 | A place is worth the ball he can give from it (DD-131) | ✅ accepted (delegated, 2026-12-01) | DD-131: DD?-G option (b); `offball::offer_worth` reads a place without the ball as at least the best ball he could give from it to a mate where the mate stands, with the same measure, one step (as ADR-101); no number added. SIM 257 |
| 131 | The screens read snapshots of the core (DD-136) | ✅ accepted (delegated, 2026-12-01) | DD-136: the crate `ds-screens` (L1) is the one reading of the career for every screen: typed snapshots (the agenda, the post), the commands a screen sends, the words apart in English; egui, the phone and any other GUI (Exact, Slint) only show and ask. No rule of the game changes |

**Accepted:** 001, 003, 004, 006, 007, 008, 012, 013, 015, 016, 017, 018, 019, 020, 021, 022, 024, 025, 026, 027, 028, 029, 030, 031, 032, 033, 034, 035, 036, 037, 038, 039, 040, 041, 042, 043, 044, 045, 046, 047, 048, 049, 050, 051, 052, 053, 054, 055, 056, 057, 058, 059, 060, 061, 062, 063, 064, 065, 066, 067, 068, 069, 070, 071, 072, 073, 074, 075, 076, 077, 078, 079, 080, 081, 082, 083, 084, 085, 086, 087, 088, 089, 090, 091, 092, 093, 094, 095, 096, 097, 098, 099, 100, 101, 102, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131 (121; 064 to 080, 082 to 112, 113 to 116 delegated, to be reviewed by the maintainer; 117 decided by the maintainer; 118 to 131 delegated). **Superseded:** 002 (by ADR-027), 005 (by ADR-055), 014 (by ADR-061), 023 (by ADR-024). **Proposed:** none.

**ADR-012 and ADR-013 are two halves of one decision.** Read them together, in order: [`PLUGINS-WORLDS-READING-GUIDE.md`](PLUGINS-WORLDS-READING-GUIDE.md). ADR-013 depends on ADR-012.

**Note on pillar 1.** ADR-013 (accepted, 2026-10-25) superseded pillar 1 of `00-foundations` §2 and replaced the **global** determinism with **local** determinism (same save + same match + same plugin configuration = same result). `doctrine/00-foundations.md` v2.0 reflects this; pillar 1 now reads "local".

**Note on ADR-015.** ADR-015 (accepted 2026-10-26) formalises the v1.0 scope reduction. It depends on ADR-012 and ADR-013, both accepted. The specific selections were resolved in ADR-016 (accepted 2026-10-27); ADR-018 (accepted) partially supersedes ADR-015 for crowd and media.

---

## 6. Language Policy

**Canonical language for technical documentation: English.**

Rationale:

- The README is already English
- The project positions itself as an international community alternative
- Commit messages, code identifiers, and ADRs are English by convention
- A single language avoids the "which version is authoritative?" problem

**Translations:** Italian is the first planned translation, in `locales/it/`. Translations are maintained by volunteers, are marked with the English version they correspond to, and are **never** the source of truth. *(planned — the `locales/` directory does not exist yet)*

**This policy is itself a decision** and is ratified in **ADR-007**.

---

## 7. How to Add a New Module

1. Pick the level (L0, L1, L2, L3) the new module belongs to.
2. Check that the module does not violate the dependency rules in §2.
3. Create the directory `specs/L{N}-{kebab-name}/`.
4. Add `00-overview.md` with the frontmatter (see §4). The overview is the "border" of the module: it declares contracts, dependencies, DoD, risks.
5. Add the sub-modules as files inside the directory.
6. Add a row to `doctrine/_index.md`.
7. Open a PR with **one module only**.
8. After merge, update `referenced_by` in the modules that now reference it.

## 8. How to Revise an Existing Module

1. Bump `version` in the frontmatter. Minor for clarifications, major for invariant changes.
2. If major, write an ADR first (or link to an existing one).
3. The previous version stays in git history; there is no archive copy.
4. Update `last_updated`.
5. Open a PR with **one module only**.
6. If the revision changes a dependency, update `referenced_by` in downstream modules.

## 9. What Packs Can and Cannot Extend

The distinction is between **content** and **structure**.

| Packs **can** extend | Packs **cannot** extend |
|---|---|
| The **registry** (roles, formations, instructions, attributes, metrics, index models) — see `L3-registry` *(planned)* | The **modules** of the specification (L0–L3) |
| **Assets** (logos, kits, stadium images, audio) — see `L3-assets` *(planned)* | The **levels** of the concentric structure (L0, L1, L2, L3) |
| **Data** (squads, players, competitions, nations) — as provided or generated data | The **doctrine** (`00-foundations.md`) |
| **Configuration** (`L0-match/balance/*.json`, `tools/ds-gui/theme.json`) | The **frontmatter schema** of a module |
| **Scripts** in the sandboxed DSL (see `L3-packs` *(planned)*) | The **dependency rules** between levels |

**Rule:** a pack that needs a new module is a pack that is trying to be a different game. A new module is an **architectural decision**, not a content extension. It requires:

1. An ADR that justifies the new module (why does it exist? why is it not a sub-module of an existing module? why is it not a pack-provided registry entry?).
2. A PR to the core repository that adds the module, with frontmatter, DoD, and `_index.md` update.
3. A review by a maintainer.

This is not a restriction on moddability. It is a boundary between "modding the content" (welcome) and "modding the architecture" (welcome, but through a PR, not through a pack). The two are different activities, with different review needs.

**Examples:**

- A pack that adds a new role: **allowed** (registry extension).
- A pack that adds a new formation: **allowed** (registry extension).
- A pack that adds a new visual skin: **allowed** (asset extension).
- A pack that adds a new type of match event: **requires a core PR** (the `EventType` enum is in L0.05, and its extension is an architectural change).
- A pack that adds a new psychological axis: **requires a core PR** (the axis is in `L2-psyche`, and adding it changes the psyche model).

The last two examples are not "forbidden to modders". They are "not doable through a pack alone". The modder writes the PR, the core team reviews it, and if accepted, the new event type or axis becomes part of the core.

**Note on ADR-012 and ADR-013:** once ratified, the **plugin system** will allow a further form of extension, the **plugin**, which is a Rust crate that implements `MatchPlugin` and ships with a `sheet.toml`. See ADR-012 for the contract. The boundary above (content vs structure) is **unchanged**: a plugin is not a pack, and it requires a PR. A pack is a bundle of content, a plugin is a piece of code. Both are welcome, but they are different things.

## 10. What Does NOT Go in This Repo

- Real licensed data (Wyscout, Opta, StatsBomb, FBref scrapes)
- Credentials, API keys, tokens
- Executables, binaries, compiled artifacts
- Personal contact information of contributors
- Anything that would violate a provider's terms of service

---

## 11. The Honesty Rule

This project was drafted with AI assistance and is honest about it. That honesty applies to the documentation too:

- If a module is a stub, say `status: draft`.
- If a decision is open, say "open" and link to the ADR.
- If a date slipped, update the date and say so in `CHANGELOG.md`.
- If you don't know something, write "unknown" rather than inventing a plausible number.

A document that lies about its own state is worse than no document.
