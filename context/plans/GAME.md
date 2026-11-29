# The whole-game plan

**What it is.** The map of Calcio Vero from the beginning to 1.0 and beyond: the levels, the work order with its proofs, the content of 0.1, the working rules and where everything lives. It is the source: docs outside the repo serve only for discussion (decision E). Updated on 16 November 2026.

## The principle: complete first, perfect later

**The priority is completing the game** (maintainer, 16 November 2026). Fidelity to reality is a tendency and one of the project's goals, not the only one: perfection does not exist. Corrections come later, with the whole game, with the beta testers. The rules that make the game stay fixed: no dice, every choice by the player, statistics derived and never tweaked (RULES A5, A5-bis).

## The levels

| Level | What it is | State | Plan |
|---|---|---|---|
| L0 · The match | Twenty-two players who think, the ball with physics, the Laws, the bench | almost closed, in calibration; resumes with the 2.5D (decision S) | [`L0-CLOSE`](L0-CLOSE.md), [`L0-CALIBRATION`](L0-CALIBRATION.md), [`L0-AUDIT`](L0-AUDIT.md) |
| L0 · Plugin | The match split into plugins behind a contract (ADR-063) | done | [`PLUGINS`](PLUGINS.md) |
| 2.5D view | The tilted board, the GUI view on desktop and Android | now, before the closure of L0 (decision S) | [`DESIGN`](GUI-DESIGN.md) |
| L1 · The season | Three leagues and the cup in the real format, every match from the engine | after the 2.5D | [`L1`](L1.md) |
| L2 · The career | Agents, scouts, youth academy, growth, full accounts, club, locker room, the coach's life (contracts and market are in L1, decision AR) | after 0.1 | ADR-060; the plan in [`L2.md`](L2.md), one block at a time |
| L3 · The modifiable game | Editor (the player is born from their data), packages, local importer, external plugins in WebAssembly, accessibility, tutorial | after L2 | [`L3.md`](L3.md); decisions 4, F–K, BE |
| 3D | Desktop only, with Bevy if mature | after 1.0 | [`DESIGN`](GUI-DESIGN.md) |

## The work order

Each step closes with its proof, and the next one does not start before.

1. **The 2.5D view** (section "The 2.5D work" of `DESIGN.md`; before the closure of L0, decision S: the metrics furthest from reality are in height, and the 2.5D serves to see their causes). Proof: the window shows the match tilted, with the figures, the ball with its shadow and interpolation at the screen refresh rate; the identical golden; the README with the 2.5D animation (WebP at 60 frames, or MP4 if GitHub does not animate it).
2. **The bench in matches** (decision T, inside L0, it is completeness): substitutions decided live from the GUI; ADR-059 step 3 (quick instructions, transitions, formation change, individual instructions); the opposition coach who reads the match, with the moment of reaction set as grade 2 on the real substitutions of the Wyscout reference; the knock that forces a substitution (OI-110); with the decisions of 16 November: each player's starting state as input (AB), free drawings instead of the 4-4-2 grid and the board that changes during the match (AL, AG), half-time, call-backs and water breaks as inputs (AM, AO), the ADR of the channels from the bench that replaces ADR-059 §2 (AP); small steps, one thinks at 10 ticks per second and moves at 50, with their ADR, before finishing the calibration (BJ). Proof: a substitution and an instruction given live replay identically from the recording; the opposition coach's twin tests (down by two goals at 85' vs ahead); the golden on glibc and musl.
3. **Close L0**, with the 2.5D as a tool: first OI-102 (the aerial game), then close-range shots (OI-100), then the rest. Proof: at least **20 comparable metrics out of 20 covered by the range** (DD-121: union of the sources' intervals, `cop` diagnostic; no diktat), and every uncovered metric with its written cause and its OI (decision L); if one is uncovered, the behavior in the field is investigated, numbers are not moved. Then the golden on glibc, musl and Windows, the match duration in `STATE.md` and the trial match prepared for the maintainer.
4. **L1, the ten steps of [`L1.md`](L1.md).** Proof: ten seasons with the same hash, the real format, plugins off.
5. **Version 0.1 · Season.** Proof: the list frozen below, complete.
6. **0.2 · Market and bench:** the market of [`L1-MARKET.md`](L1-MARKET.md) (contracts, treasury, windows, transfers, loans, the sporting director place, decision AR) and the coach's recommended modules of [`L1-COACH.md`](L1-COACH.md) (channels, talks, "if, then" plans, tactical meeting, leaders, decision AQ) and the **press conferences** (brought forward from 1.1, maintainer, 2026-11-24: the same piece-by-piece mechanism as talks, `L2.md` decision BC), one at a time, each off without breaking anything. Proof: ten years of market with the same hash; each module on and off leaves the golden deterministic.
7. **L2, first half** ([`L2.md`](L2.md)): growth, staff, the growing market (agents, modern contracts, the rest of the world, foreign leagues as modules), the club and the accounts; the playable president place (decisions AK, BD). Proof: ten years of growth, market and accounts deterministic. Then **0.3 · Club**.
8. **L2, second half** ([`L2.md`](L2.md)): the youth system and academies, licenses, career, locker room, facilities, the playable staff places. Proof: a ten-year career with the same hash. Then **0.4 · Career**.
9. **The coach's life**, optional module after 0.4 ([`L2.md`](L2.md), decision BA): the house, personal money, people.
10. **L3.** Proof: a value changed by the editor and an external package leave the match deterministic. Then **1.0** on desktop.
11. **Android**, then **1.1** (fans and the rest of the media: rumors, ratings; conferences are in 0.2), then **3D** on desktop, if Bevy is mature.

## 0.1 · Season, frozen content

Decision N: whatever is not in this list goes after 0.1, unless the maintainer decides explicitly.

- [ ] The 2.5D view in the GUI (step 1)
- [ ] The bench in matches: live substitutions, quick instructions, the opposition coach who reads the match (step 2)
- [ ] L0 closed (step 2)
- [ ] L1 complete: three leagues, the cup, the calendar, the standings, the coach, the body, discipline, the week
- [ ] The foundations of 16 November (decision AQ): the actor model for every role (AH), roles as data with the coach place (AI, AK), the database (AD, AE), the free board that changes during the match (AL, AG)
- [ ] The season GUI: the board, tabbed sticky notes, the calendar with the agenda, the squad, the standings, the player card, the match
- [ ] The reporting file (seed, dated choices, engine version) with the "report a problem" button; the local error log, without uploads
- [ ] Binaries for Windows, Linux and macOS
- [ ] The golden verified also on ARM64 in CI (decision P)
- [ ] **Maintainer's task:** a lawyer reviews decisions F–K on real data and assets (decision Q). Reminder when L1 reaches step 9.

## The versions (decision BF)

Each version: what it brings, the proof that closes it, who it goes to, what is needed before release. The detailed content is in the level plans; this table is the source for versions (decision E: no separate `RELEASES.md`).

| Version | What it brings | The proof | To whom | Before release |
|---|---|---|---|---|
| **0.1 · Season** | the whole season, the free board, the foundations (actor, roles, database), the 2.5D; the list frozen above | ten seasons with the same hash; L0 closed (decision L); the season is played from the GUI | a few testers | legal review of decisions F–K (decision Q); the golden on glibc, musl and ARM64 (decision P); the reporting file |
| **0.2 · Market and bench** | the market of [`L1-MARKET.md`](L1-MARKET.md), the playable sporting director, the coach's recommended modules of [`L1-COACH.md`](L1-COACH.md), press conferences | ten years of market with the same hash; each module on and off leaves the golden deterministic | the testers | the ADR amending ADR-060 (decision AR) |
| **0.3 · Club** | growth, staff, the growing market, foreign leagues as modules, the club and the accounts, the playable president ([`L2.md`](L2.md)) | ten years of growth, market and accounts with the same hash; age curves calibrated (decision AS) | the testers | the real economic rules as data, with sources in `SOURCES.md` (decision AY) |
| **0.4 · Career** | the youth system and academies, licenses, career, locker room, facilities, playable staff places ([`L2.md`](L2.md)) | a ten-year career with the same hash | everyone | module cost measured on a modest computer (decision AX) |
| **The coach's life** | optional modules: the coach's life, players' private lives (decision BA) | the same hash with modules on and off | everyone | — |
| **1.0** | L3: the editor (the player is born from their statistics), packages, the importer, external plugins, accessibility, the tutorial, polish ([`L3.md`](L3.md)) | a value changed by the editor and an external package leave the match deterministic; data round-trip; every screen from the keyboard and the screen reader | everyone, on desktop | legal review of packages and importer (decisions G–K); documentation of the formats |
| **1.1** | Android (ADR-061), then fans and media (decision BC; conferences already in 0.2) | the same golden on Android; ten years of fans and media with the same hash | everyone, also on the phone | lightweight module profiles measured on the phone |
| **After** | 3D on desktop, if Bevy is mature | — | — | — |
| **After 3D** | the player career, with gamepad or keyboard, desktop only (decision BI, [`L2.md`](L2.md)), very calmly | the same hash with and without a human on the field (small steps are already in L0, decision BJ) | everyone, on desktop | — |

**How a version is released:** the `v*` tag is set by the maintainer (an agent cannot push tags on GitHub); the workflow builds the binaries for Linux, Windows and macOS; on Codeberg the release is created with its API; the changelog and the README table are updated in the same pass.

## The working rules

- **A single writer on main** (decision O, RULES C1): main is written only by Claude Code; whoever works in parallel uses a branch and leaves them the merge line.
- **Delegated decisions** (DD) remain to be reviewed without a cap (decision M): the maintainer reviews them whenever they want; each one is cancelled with a revert.
- **The autonomy mandate** of 16 November: Code continues on its own within RULES and VISION, with LUNA and the real match for every decision (`STATE.md`, "Active mandate").

## Where things live

| Thing | Where |
|---|---|
| The bookmark: where we are, the next step, the OIs | [`context/STATE.md`](../STATE.md) |
| The working rules | [`context/RULES.md`](../RULES.md) |
| The vision and the foundations | [`doctrine/VISION.md`](../../doctrine/VISION.md), [`doctrine/00-foundations.md`](../../doctrine/00-foundations.md) |
| Decisions taken with the maintainer, 15 and 16 November | [`DECISIONS-2026-11-15.md`](DECISIONS-2026-11-15.md) |
| Decisions on the model's shape | [`doctrine/adr/`](../../doctrine/adr/) |
| L0: closure, calibration, re-check, comparison with the ideal plan, plugins | [`L0-CLOSE`](L0-CLOSE.md), [`L0-CALIBRATION`](L0-CALIBRATION.md), [`L0-AUDIT`](L0-AUDIT.md), [`L0-IDEAL-COMPARISON`](L0-IDEAL-COMPARISON.md), [`PLUGINS`](PLUGINS.md) |
| L1 | [`L1.md`](L1.md) |
| The GUI, the views, the player card, Android | [`context/plans/GUI-DESIGN.md`](GUI-DESIGN.md) |
| The sources of every number | [`L0-match/balance/SOURCES.md`](../../L0-match/balance/SOURCES.md) |
