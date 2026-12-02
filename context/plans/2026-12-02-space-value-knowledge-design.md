# Design: what a zone is worth, as each player knows it (2026-12-02)

Status: approved by the maintainer on 2026-12-02 (brainstorming of the same day); the two points under "Open" stay open for him.

## Intent and why

The engine's player passes forward half as often as a real one (own third: 32% against 64%) although his forward receivers are freer than real ones and his forward passes almost always arrive. The cause found on 2026-12-02 (`L0-CALIBRATION.md`, "Every metric as an effect, again at SIM 262"): the value of a space in his thought (ADR-052 §3, `ThoughtBalance::space_value`: `1 + near + chance / possession_value`) grows by `near`, a linear and unsourced term, so twenty metres up the pitch are worth almost nothing (1,27 -> 1,42), while the real game, and the engine's own game, make a possession four to five times more likely to reach a shot from the middle than from the own third. The player does not know what his world's football is worth.

The maintainer's intent, in his words: the forward pass is worth more than a pass back or across, and this must be rendered **without reducing the players' freedom**; the real metrics give the world its starting point, and from there the world lives by the game's own development ("le metriche wyscout ci permettono la taratura iniziale del motore poi sono le nostre scelte di sviluppo del mondo di gioco a renderle realistiche"); each player knows it in his own way; it is the foundation of a future growth system (training, matches).

## Goals

1. Each player reads what a zone is worth from **knowledge**, not from a declared curve: the chance that a possession from that zone ends in a goal, in the units of the thought (`possession_value`).
2. **A — the common base.** At the start of the first season every player knows the same table, the real one (the declared source), and reads it as sharply as his game reading allows.
3. **B — the actor's own knowledge.** Each player's knowledge moves with what he lives: the possessions that pass through him, zone by zone, in his matches; his belief is his starting knowledge weighed against his experience.
4. The engine's own possession value by zone is measured at every `SIM_VERSION` and compared with the real one: the check that the world stays football.

## Non-goals

- No bonus for a forward pass, no ban on a pass back or across, no option removed or forced (the maintainer: freedom kept).
- The context (tactic, score, minute) does not enter the value of a zone: it enters the player's appetite for risk, as today (the real forward share moves by 2-4 points with the score and the minute, `wyscout_possession_value.py`).
- No growth system here (training, form, characteristics that change): B only stores and reads experience; the growth system is a later project that will read the same store.
- No per-character bias of the table (approach C, rejected).

## Anti-goals (a failure even if it works)

- A number chosen by looking at a metric (A5-bis): the starting table is the source, declared; the weight of experience comes from the world's data; nothing is retouched because a metric moved.
- A table the engine reads that the player could not know (ADR-112: knowledge is the actor's).
- Dice anywhere (ADR-035): learning is counting, deterministic.
- L0 depending on L1: the match takes a knowledge as input and works without one.

## Constraints

- ADR-052 §3 (the value of a space) is amended; ADR-112 (the vault: only the actor reads his own); ADR-041 (one crate per responsibility); ADR-061 (one core); plane B for what the career shows.
- `possession_value` (0,02) stays the unit: a goal is worth 1/0,02 = 50 units of keeping the ball.
- Determinism, the goldens and seeds regenerated at the SIM, a twin red before and green after, the 42..101 measure.
- Memory: the measures run one cargo job at a time.

## Approaches

| | What | Trade-off |
|---|---|---|
| **A** | one table for the world, each player reads it as sharply as his game reading | simple, works in one match, no new number; static by itself |
| **B** | each player learns his own table from his matches | the most true and dynamic; needs the career (L1) and has nothing to learn in one match |
| C | the table bent by character | rejected: invents "how much", and character already enters the appetite for risk |

**Picked by the maintainer:** A now, as the base of every player in the first season, and B built in parallel as the foundation of the actor's decisions, A being B's starting knowledge.

## Decided in the conversation

- The source of knowledge is **the engine's own world**, with the real table as the start (the maintainer: "la seconda dà al gioco più varietà e veridicità").
- Knowledge is **per player** ("mi piace molto la seconda").
- A now, B in parallel ("io implementerei A ... in parallelo costruirei B").
- The weight of the starting knowledge against lived experience is **the experience the player already has when the world begins**, read from the world's data: an old pro changes his mind slowly, a youngster learns fast ("sì mi piace molto").

## The design

### 1. The knowledge table

`K(z)`: for each zone `z` (a tenth of the length from the side's own goal × flank / inside, as `probes/wyscout_possession_value.py`), the share of a side's acts from `z` after which the same possession scores. The starting table is the real one (Wyscout Serie A 2017-18, the column "goal after"; declared in `balance/`, with its source). The engine's own table is measured the same way (`examples/possession_value_probe.rs`, its goal attribution to be fixed first: it reads the goal of the side between its act and the other side's next act).

### 2. The value of a space (ADR-052 §3 amended)

`space_value(p) = 1 + max(chance(p), K'(zone(p))) / possession_value`, where `chance(p)` is the shot from `p` (unchanged) and `K'` the player's own knowledge. The `near` term goes. The max, not a sum: the chance that the possession scores already contains the shot from there. The loss side reads the same knowledge from the opponents' side: the ball lost at `p` is worth `K'` of the mirrored zone to them.

### 3. A: sharpness

`K'(z) = r · K(z) + (1 − r) · mean(K)`, with `r` the player's game reading in `[0, 1]` (a characteristic, read by the actor in `ds-orchestrator`, ADR-112) and `mean(K)` the table's mean over the pitch: a poor reader sees the zones as more alike than they are. No new number.

### 4. B: experience

Per player, two counts per zone, kept by the season (L1): `n(z)` the acts of his side's possessions from `z` he took part in, `g(z)` those after which the possession scored. His knowledge:

`K(z) = (w · K0(z) + g(z)) / (w + n(z))`

`K0` his starting knowledge (the real table at the world's start; for a player who joins later, the world's table of that moment), `w` the weight of what he knew before: the number of such acts he would have lived before the world began, `w = seasons_before · acts_per_season`, both from the world (seasons from his age and a sourced debut age; acts per season measured from the engine's own matches). Counting, deterministic; A's sharpness then reads this `K`.

### 5. Where things live

- `ds-calculator`: the formula (the value of a space with `K'`, the blend of A, the update of B): pure functions.
- `ds-orchestrator`: the actor reads his own knowledge and his game reading (ADR-112).
- `ds-match`: the match takes an optional knowledge per player (default: the starting table) and records, per player, the acts of possessions and their end (a fact of plane B), so the season can count.
- L1: a season plugin (one responsibility, ADR-041; a new crate `ds-knowledge` or inside `ds-body`'s family) keeps `n`, `g`, `w` per player, updates them after each match from the record, hands them to the next match, and saves them.

### 6. Verification

- Twins: (a) the same free mate twenty metres forward or back, the forward pass worth more by the knowledge, red before (the `near` term); (b) two readers, the poorer sees the zones flatter; (c) the same player before and after a season of possessions that scored from one zone, his knowledge of it higher.
- SIM bump for A (and one for B when it reaches the match), goldens and seeds, the 42..101 measure; the forward share against the real one (`choice_zone_probe`), the engine's possession value against the real table.
- The season: the knowledge of a world moved by its matches, readable as a probe.

## Left to the builder

- The zone grid (tenths × flank/inside, as the probes) and the mirroring of the loss side.
- The fix of the engine probe's goal attribution before its table is compared.
- Whether B's counts live in a new crate or an existing L1 plugin.
- The scale of game reading: the characteristic is read on its own scale and brought to `[0, 1]` the way the other characteristics are read in the thought (Claude's call: the same normalisation, no new range).
- The real table's "goal after" column: if `wyscout_possession_value.py` gives only "shot after", add the goal column with the same possession rule before declaring the source (Claude's call).
- How the thought reads a lost ball today, before the loss side is mirrored onto the knowledge: read it first, keep its form, change only where the value comes from.

## Decided after order 003 (the maintainer, 2026-12-02)

- `possession_value`, the unit of the thought, is measured from the same source as the table, with its definition fixed before measuring: the share of a side's possessions that end in its goal. Order 003 showed that the declared 0,02 makes the zones' gain smaller than the old `near` term in the own half, so the forward share fell (32% -> 27%).

## Open (for the maintainer or a source)

- The debut age that turns a birth year into seasons of experience: a source to find (a declared average, e.g. from real league data), not a chosen number.
- Whether a player's knowledge is reset or kept when he changes club (it is his, so kept, as proposed).
