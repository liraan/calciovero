# ADR-113 — The season contract: the core, the five moments, the shared card (DD-64)

- **Status:** Accepted (delegated, 2026-11-24) — to be reviewed by the maintainer
- **Date:** 2026-11-24
- **Decision:** DD-64
- **Implements:** `context/plans/L1.md`, step 1 ("The ADR of the season contract"); decisions 1, 2, 3, 4, 6, B, J, X, AC, AD, AQ of `DECISIONS-2026-11-15.md`
- **Depends on:** ADR-003 (plane A), ADR-012 (chronicle), ADR-013 (manifest), ADR-029 (seed), ADR-035 (no dice), ADR-041 (one crate per responsibility), ADR-055 (view model), ADR-059, ADR-060, ADR-063 (match plugin contract), ADR-065 (record)

## The problem

L1 is a whole season played by the L0 engine. `L1.md` describes it as a small core and thirteen plugins; the decisions of 16 November fixed its pieces (external plugins only in WebAssembly, declared optional readings, module tiers, results arriving with game time, the SQLite database, the shared card). What is missing is the written contract a plugin must respect, and from which the core, the first plugin and the tests start: without it, every plugin would invent its own shape, and the season would be neither composable nor reproducible.

## Decision

1. **The core, `ds-season`, holds only time, record, events and saving.** It knows nothing about football. It advances **one day at a time** and in each day calls the plugins at **five fixed moments**, in order:
   - `DayStarted` (start of day: recoveries, sessions, deadlines);
   - `BeforeMatches` (lineups announced, suspensions applied);
   - `AfterMatch` (for each match played that day, in match-id order: result, cards, knocks);
   - `DayEnded` (standings, end of matchday);
   - `SeasonEnded` (promotions, relegations, renewals, ages), once.
   It is the same design as the match (ADR-063): the day in place of the tick, the moments in place of the phases.

2. **`ds-season-api` is the public crate, twin of `ds-match-api`.** A plugin is a type implementing
   ```rust
   pub trait SeasonPlugin {
       fn card(&self) -> PluginCard;
       fn run(&mut self, moment: Moment, world: &mut SeasonWorld<'_>) -> Result<(), PluginError>;
   }
   ```
   `SeasonWorld` is the observable state of the season: the date, the already-born events, the public views of other plugins declared in the card, the database connection limited to its own tables, and the channel for emitting events. No public field of the state: reading and writing go through the door (ADR-003, ADR-041).

3. **The card is single, in a shared crate** (`ds-plugin-api`, decision AQ), used by `ds-match-api` and `ds-season-api`, with **one validator only**. It contains: the name (unique), the version, the moments or phases it acts at, the dependencies, the readings (each mandatory or **optional with what it does without**, decision B), the writes (its tables, with its prefix), the **tier** (decision X: `Core`, `Recommended`, `Optional`; replaces the match's `Weight::Core/Detail`) and the declared **cost** (time per match or per matchday, for the GUI on the phone). The validator rejects an undeclared reading, a write outside the prefix, a dependency cycle, a `Core` plugin depending on a switch-off-able one.

4. **Plugin order is decided by dependencies, ties by name**: a deterministic topological sort, the same at every start. Switching off a `Recommended` or `Optional` plugin does not change the order of the others.

5. **Plugins speak only with events and data.** Season events have English names (ADR-007), their fields and their cause, and each its own chronicle text (ADR-012 §5-6): `DayStarted`, `LineupAnnounced`, `MatchPlayed`, `Injury`, `Recovered`, `Booking`, `Suspension`, `SuspensionServed`, `SessionHeld`, `StandingsUpdated`, `StageCompleted`, `Promoted`, `Relegated`, `Qualified`, `ContractRenewed`, `SeasonEnded`. A new plugin adds its own events in its own namespace, without touching the core.

6. **Only the Matchday plugin (`ds-matchday`) calls the match engine**, from the door of `ds-match` (`simulate_from_seed`, and `simulate_from_seed_recorded` for our team's matches). No result is extracted from team strengths. **Each match's seed** is a pure function of the world seed, competition, matchday and match (ADR-029), in `ds-core`: the same match has the same seed whatever order it is played in.

7. **Results arrive with game time** (decision AC). The matches of a day read the state as it is at `BeforeMatches` and do not read each other: they can be played **in parallel and ahead** of the GUI clock. Their effect enters the season only in `AfterMatch`, in match-id order: the result does not depend on how many cores there are nor on when it is looked at.

8. **Versions.** `SEASON_VERSION` (in `ds-season`) is separate from `SIM_VERSION`: it rises when, with the same seed and choices, the season comes out different due to a change in a season plugin; an engine change raises only `SIM_VERSION`. Every bump has its own entry in `CHANGELOG-SEASON.md`.

9. **Saving** holds the world state, each plugin's state under its name, and the manifest (ADR-013): active plugins with version and tier, `SIM_VERSION`, `SEASON_VERSION`, the seed, the fingerprint of the world database from which the career started (decision J). Our team's matches are saved with their compressed record in a separate file (ADR-065), referenced by name; of the others only result and events remain. With a new engine the season continues from the next match and the game says so; matches already played stay as they were (decision 3). Module choice is made at the start of a career and changes only between seasons, as a dated choice in the manifest (decision X).

10. **The database** (decision AD) is SQLite bundled in the game, and **only `ds-db` talks to SQLite**: today `ds-db` is the vault of plane A, and remains so (ADR-112); L1 extends it to the world and the season. Each plugin describes its tables as data in its card, with its name's prefix (`roster.*`, `discipline.*`); `ds-db` creates them, applies the declared migrations and gives each plugin a connection that writes only in its prefix and reads only what it declared (SQLite's authorizer). Players' hidden characteristics stay behind the door: a season plugin asks the actor for readings like the engine (ADR-112), never for the latents.

11. **Official plugins are compiled into the game; external ones only WebAssembly** (decision 4), deterministic, with canonicalised NaNs and a fuel limit per matchday, through the same door and with the same card.

12. **The proofs** (`L1.md`, "Tests, golden and gates"):
    - the **small golden**: a 4-team league (12 matches), the same hash, at every commit (C2) (2026-11-24: one match costs seconds, the 120 matches of 2 series of 6 teams for 2 seasons would be minutes at every commit; they go in the full golden);
    - the **combinations of switch-off-able plugins** on the small world, at every commit;
    - the **invariants** (everyone meets everyone, nobody plays twice on the same day, points add up, no suspended player on the pitch, no empty squad), at every commit;
    - the **full golden** (ten seasons of the whole world), overnight and before a merge of the season engine;
    - an example plugin, created from the **template for contributors**, passes the tests without touching the core (closing step 2).

## With LUNA

Finger: a day, five moments, a card. LUNA: the season is the match seen from afar. The same design (a core that knows no football, plugins that do, one door for data and for the engine) makes the season composable by players and by contributors, and bit-for-bit reproducible like the match.

## Rejected alternatives

- **A core that knows the calendar and the standings:** simpler at first, but every new format (play-offs, groups, cups) would change the core; the format is data (ADR-060).
- **Two cards, one for the match and one for the season:** two validators that diverge (decision AQ).
- **Playing a day's matches in sequence, each on the state left by the previous one:** the result would depend on order and they could not be played in parallel and ahead (decision AC).
- **Extracting results from team strengths for others' matches:** against "every match played by the same engine" (`L1.md`) and against ADR-035.

## Consequences

- Step 2 of `L1.md` starts here: `ds-plugin-api` (the card and the validator, moved from `ds-match-api` with identical golden), `ds-season-api`, `ds-season` with an empty season that advances day by day and saves, the example plugin and the template.
- The match's `Weight` becomes decision X's tier; L0 plugins' cards declare theirs (`Core` or `Recommended`) without changing behaviour.
- `ds-db` takes `rusqlite` with SQLite compiled in: a new dependency, to be verified on Android and WebAssembly before step 3.
