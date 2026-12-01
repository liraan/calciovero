# L1-season/ — the second ring: a season around the match

**Responsibility (one sentence):** a whole season of a world, a day at a
time, with every match played by the L0 engine — its plugins, its data and
its code, together. It depends on `L0-match/` and `doctrine/`; the match
never knows the season.

| Directory | What it holds |
|---|---|
| [`crates/`](crates/) | the season, one responsibility per crate (ADR-041), each module a plugin behind one contract (ADR-113) |
| [`world/`](world/) | the world as a folder of clear files: nation and series, clubs, coaches, players, names (`world/v1/`, its format in `FORMAT.md`); what a file says wins, what it leaves out is made from the seed |
| [`balance/`](balance/) | the season's declared parameters (the body, discipline, the week's sessions), one JSON each, with its source |
| [`reference/`](reference/) | real data the season is measured against (11 Serie A seasons from openfootball, CC0) |
| [`PLUGIN-TEMPLATE.md`](PLUGIN-TEMPLATE.md) | how to write a new season plugin |
| [`CHANGELOG-SEASON.md`](CHANGELOG-SEASON.md) | every change of season behaviour, with its `SEASON` version |

## The crates, from the inside out

| Crate | Responsibility |
|---|---|
| `ds-season-api` | the contract of a season plugin: its card, its moments of the day, the events it tells |
| `ds-season` | the core: the clock (a day at a time), the plugins in order, the events, the save; it knows no football |
| `ds-world` | the world plugin: the clubs, made from the pack and the seed |
| `ds-calendar` | the competitions and the calendar (a double round robin today) |
| `ds-roster` | the squads: identity, birth year, role, body, shirt |
| `ds-coach` | the coach, an actor like the players: the eleven, the plan, the takers, the substitutions as he sees them (ADR-114, ADR-127, ADR-128) |
| `ds-matchday` | the only plugin that calls the engine: the day's matches played as the coaches announced them |
| `ds-standings` | the table (and `examples/season_realism`, the season against real seasons) |
| `ds-body` | fatigue and damage from one match to the next, the morning's recovery, the injuries (ADR-125) |
| `ds-discipline` | cards counted over the season, bans |
| `ds-week` | the week between matches: the sessions and their load |
| `ds-career` | the playable career: one club in human hands, the agenda (ADR-129), save and load; what every screen reads |
| `ds-screens` | what every screen shows of the career, read once (ADR-131): typed snapshots (the agenda, the post), the commands a screen sends, the words apart; the GUIs are adapters |

## Three rules you will meet here

- **Every module is a plugin** and speaks only through events (plane B):
  a screen, the save and the other plugins read the same record.
- **No die** ([ADR-035](../doctrine/adr/035-no-dice-in-simulation.md)): the
  same seed and the same inputs give the same season, to the last event.
- **What the human sees is what his coach sees:** names, roles, results,
  tiredness, bans; never a hidden characteristic (ADR-112).

## Run it

    cargo run --release -p ds-standings --example season_realism -- 42..44   # three seasons against real Serie A
    cargo test --release -p ds-career                                         # a career played, saved and resumed

The plan of this level is [`context/plans/L1.md`](../context/plans/L1.md);
the coach's study is [`context/plans/L1-COACH-STUDY.md`](../context/plans/L1-COACH-STUDY.md).
