# The chain's work plan while Claude Code is away (2026-12-02)

For the coordinator (`context/prompts/OPENCODE-COORDINATOR.md`). It says **what to open next, in which order, how to review it, and when to stop and ask**. It does not replace the rules: `CLAUDE.md`, `context/RULES.md`, `context/prompts/OPENCODE-CHAIN.md` win over anything here.

Each item carries a label:

- **[GO]** the coordinator writes the order from the text here and opens it;
- **[ASK]** first a question `Q-n` to the maintainer (`target/chain-questions.md`, options A/B/C with "Consigliata"); the order opens only after his answer, and follows it;
- **[STOP]** the maintainer's or Claude Code's alone: do not open anything, do not ask; skip it.

Work the tracks in the order written. One order at a time. When every item is done or blocked, write one `M-n` to the maintainer ("il piano è finito: ecco cosa resta bloccato e perché") and open nothing more.

## How to review an order (every order)

A report is ready to merge only if **all** of these hold; the first that fails decides.

1. **The branch does what the order says, and only that.** `git diff --stat origin/main...oc/<NNN>`: every touched file is one the order names or obviously needs (its tests, the CHANGELOG, the goldens it regenerates). A file outside that: a fix order ("revert <file>: not part of order NNN").
2. **No number chosen by looking at a metric (A5-bis).** In `git diff origin/main...oc/<NNN> -- '*.json'` every changed or new number either comes from a source named in its `_source` and in `SOURCES.md`, or is a count/measure the order itself asked for and the report shows how it was measured. A number "adjusted" after a measure: reject, and write `M-n` (this is the rule the maintainer cares most about).
3. **No test made easier.** In the diff of existing tests, no removed `assert`, no wider tolerance, no threshold moved, no `#[ignore]` added. If a test had to change because behaviour changed, the order must have said so and the report must say why. Otherwise reject.
4. **No dice, determinism kept (ADR-035).** No `rand`, no `HashMap`/`HashSet` iteration in a decision (only `BTreeMap`/`BTreeSet` or sorted vectors), no tie broken by list order without a stated rule.
5. **Knowledge stays the actor's (ADR-112).** `ds-match` does not read a characteristic or a player's knowledge to decide for him; only the actor in `ds-orchestrator` reads his own. Formulas live in `ds-calculator`, season state in its own L1 crate (ADR-041).
6. **Behaviour change = the full kit.** If goldens or seeds moved, the branch must have: the `SIM_VERSION` bump (`L0-match/crates/ds-match/src/save.rs`) or, for the season, `SEASON_VERSION` (`L1-season/crates/ds-season/src/lib.rs`); the `CHANGELOG-SIM.md` / `CHANGELOG-SEASON.md` entry; the regenerated goldens and seeds; a twin test that the report shows **red on `origin/main` and green on the branch**; for a SIM, the measure `ds-reference 42..101` written in `context/plans/L0-CALIBRATION.md`. Goldens moved without a bump: reject.
7. **The measure does not get worse.** For a SIM: the covered metrics (`ds-reference compare`) must be **at least as many as on `main`** (SIM 262: 21 of 24; take the number from the last section of `L0-CALIBRATION.md`), and the metric the order aims at must move towards the real value. If it gets worse, **do not merge and do not retouch numbers**: keep the branch, write `Q-n` (A: keep it on its branch / B: merge anyway / C: a fix order you describe) with the numbers before and after. That is how SIM 263 (the imagined reach) was judged.
8. **C2 green**, run by you on the merge (`bash context/scripts/session.sh close`), never trusted from the report alone.

At most **two fix orders** for the same order; at the third failure, stop that track and write `M-n` with what failed.

## Track 1 — A, the common base (design `2026-12-02-space-value-knowledge-design.md`)

- **003** (open: `oc/003`, SIM 263): review with the list above. Specific checks: `near` is gone from `ThoughtBalance::space_value`; the twin `the_forward_zone_is_worth_more_than_the_back_one` red on `origin/main`; ADR-052 carries its amending line; the measure reports the forward share by zone (`choice_zone_probe`) against real (own third: engine 32%, real 64%) and the engine's goal-after table against real. If covered metrics drop below `main`'s: rule 7.
- **004** [GO] as written in `2026-12-02-space-value-knowledge-plan.md` (tier 2). SIM 264 if 003 is 263.

## Track 2 — B, each player's own knowledge [GO, in this order, after 004 is on `main`]

Design §4-§5. Today's code facts the orders rely on:

- The season passes per-player state between matches through events, as `ds-body` does: in the morning of a match day it emits `BodiesAtKickOff`; `ds-matchday::start_on` reads it; `ds-matchday::play` runs `ds_match::simulate_keyed` and writes what came out into `MatchPlayed`'s fields (`bodies`, cards); `ds-body` reads them at `Moment::AfterMatch` and keeps them in its saved state (`Body::state` / `Body::restore`). **B copies this pattern exactly.**
- A player's identity in the world is `club × 100 + number` (`ds-roster::Player::id`), his year of birth `Player::born`, the first season `ds_roster::FIRST_SEASON` (2026). `ds-matchday::build` maps match slots to identities (`keys`).
- The engine's events do **not** carry the actor's position; the possession probe (`tools/ds-reference/examples/possession_value_probe.rs`) reads positions from the tick record. So the match itself must record the acts by zone (order 005).
- The zone grid is the one of `balance/zone_worth.json`: tenth of the length from the side's own goal (0..9) × flank (outer fifth of the width either side) / inside: 20 zones, index `z = tenth + 10 · flank`.

**Order 005 — the match records each player's possession acts (plane B, observation only; no SIM).**
In `ds-match`, while the match runs, keep for every on-ball act (Pass, Shot, Clearance, Dribble — the probe's set) the actor, his side and his position at that tick (where the event is emitted, `MatchState::emit_event` in `state.rs`, or wherever the position is at hand). At the end (`MatchState::finish`, next to the end bodies) turn them into `MatchResult::possessions: Vec<PossessionAct>` with `PossessionAct { player: PlayerId /* the match slot */, zone: u8 /* 0..19 */, scored: bool }`, using **the probe's rule, moved into one pure function** (put it in `ds-stats`, e.g. `ds_stats::possession::attribute(acts, goals, length, width)`): a possession is a run of on-ball acts of the same side; an act is `scored` if a Goal of that side (an own goal counts for the other side) comes after it and before the other side's next on-ball act. Then make `possession_value_probe.rs` use `r.possessions` instead of its own loop.
Field with `#[serde(default)]`; **it must not enter the state hash or the events**: `state_hash`, goldens and seeds must stay identical (if any moves, stop and report — it means the record acts).
Tests: the pure function on a hand-made run (two possessions, a goal in the second: only the second's acts scored; an own goal); the probe on seeds 42..101 prints **the same table as order 001's report** (engine column) — the proof that nothing changed. No SIM, no SEASON. Tier 2.

**Order 006 — the season keeps what each player lived (L1, new crate `ds-knowledge`; SEASON bump).**
A new crate `L1-season/crates/ds-knowledge` (ADR-041: one responsibility), a `SeasonPlugin` built like `ds-body`'s `Body`:
- `ds-matchday::play` writes into `MatchPlayed` a field `possessions`: per identity (via `keys`, as the cards), per zone, the match's counts, `id:z:n:g` comma-separated, only zones with `n > 0`.
- `Knowledge` (the plugin) at `AfterMatch` adds them into its state `BTreeMap<u32, [(u32, u32); 20]>` (identity → per zone `(n, g)`); `state()`/`restore()` as JSON, empty state = nobody has lived anything.
- In the morning of a match day it emits `KnowledgeAtKickOff` with every identity that has `n > 0` in some zone (same compact form). Nothing reads it yet.
- Register it where `ds_body::Body` is registered (search for it), with a version string, in the validator's order next to the body.
Tests: a season of a few days with a fake `MatchPlayed`: the counts add up, survive save/restore, the event says them. Then: `SEASON_VERSION` 13 → 14, `CHANGELOG-SEASON.md`, the season goldens regenerated (the fingerprint moves because of the new events — say so). The L0 goldens must not move. Tier 2.

**Order 007 — the weight of what a player knew before the world began [ASK first].**
`w = seasons_before · acts_per_season` (design §4), with `seasons_before = max(0, FIRST_SEASON − born − debut_age)`.
- `acts_per_season`: **measured**, not chosen: the mean, over the players who played at least one match, of their total acts (`Σ n`) in one season of the engine at the current SIM (seeds 42..44, report each and the mean). It is a unit, not a target (A5-bis allows it; say how it was measured in `SOURCES.md`).
- `debut_age`: **needs a source.** Before opening the order, ask: `Q-n · fonte · l'età d'esordio per l'esperienza iniziale dei giocatori` — A) l'esecutore cerca una fonte pubblicata (età media di esordio da professionista in un campionato maggiore), la cita in `SOURCES.md` e te la propone prima di usarla (Consigliata); B) la scegli tu: scrivi l'età e la fonte; C) per ora nessuna esperienza iniziale (`w` = la sola stagione di `acts_per_season`, uguale per tutti) finché non c'è una fonte. Follow the answer; with A, the source goes to the maintainer as a second question (accept / reject) before the number is written.
- Where: the numbers in `L1-season/balance/knowledge.json` with `_source`; the pure function `ds_knowledge::prior_weight(born, first_season, debut_age, acts_per_season) -> f64`, tested (an old pro weighs more than a youngster; a player younger than the debut age weighs 0). No behaviour yet: no SEASON bump unless the fingerprint moves. Tier 2.

**Order 008 — the match reads each player's own knowledge (behaviour of the season; SEASON bump; no SIM if the engine alone is unchanged).**
- `ds-calculator`: `ZoneWorth::lived(&self, w: f64, lived: &[(u32, u32); 20]) -> ZoneWorth`, per zone `(w · K0(z) + g(z)) / (w + n(z))` (design §4); `w = 0` and `n = 0` → `K0` (guard the division). Tests: no experience → `K0`; many scoring acts from one zone → that zone higher (the design's twin (c)).
- `ds-orchestrator`: `GroundTruth` keeps an optional `BTreeMap<PlayerId /* identity */, ZoneWorth>` (`with_knowledge(...)`); `GroundTruth::zone_worth_of(player) -> &ZoneWorth` (his, else the common table). **The actor reads his own** where order 004 reads the common table for him (sharpness then applies on top, as 004 does). Engine-side callers keep the common table (ADR-112), as 004 says.
- `ds-match`: `simulate_keyed_knowing(match, world_seed, keys, identity_roles, knowledge, config)`; `simulate_keyed` calls it with no knowledge. **Twin:** with no knowledge the result is identical to `simulate_keyed` bit for bit (state hash), so the L0 goldens and `SIM_VERSION` do not move; a scene test in `ds-orchestrator`: the same carrier, a mate forward, a player whose knowledge of the forward zone is higher values the pass forward more.
- `ds-matchday`: reads `KnowledgeAtKickOff` (like `start_on`), computes each man's `w` from `born` (007) and his `ZoneWorth::lived`, passes it to `simulate_keyed_knowing`.
- `SEASON_VERSION` 14 → 15, `CHANGELOG-SEASON.md`, season goldens regenerated. Measure (report only, no retouch): `cargo run --release -p ds-standings --example season_realism -- 42 44` before and after; a probe `ds-knowledge/examples/world_knowledge.rs` printing, after one season, the mean table of the world's players against `K0` by zone. Tier 2.
- **Stop and ask** if L1 has transfers that change a player's identity (`id = club × 100 + number`): his knowledge must follow him (design, open point 2: "kept"); then `Q-n` on how to key it.

After 008: write `M-n` to the maintainer with the season measure and the world's table; B is done.

## Track 3 — after B, by priority

Diagnosis orders are **read-only**: a probe in `tools/ds-reference/examples/` (or `probes/` for real data), a report with numbers and the cause found, no behaviour change, no SIM. A fix comes as a separate order only when the label allows it.

1. **The shot aimed inside the frame that ends wide** (28,7% of the engine's "on target" shots end in a goal kick; `HANDOFF.md` §4 point 1). Diagnosis [GO]: for the shots aimed inside the frame, where the ball goes and why (the kick's error angle, the deflection, the keeper). Fix: [GO] if the cause is a bug (a wrong sign, a frame measured wrongly, a unit); [ASK] if it is a mechanic or a number.
2. **The taker of an indirect free kick shoots at goal directly.** A goal cannot be scored directly from it (Law 13), so the thought must see no chance in a direct shot from an indirect free kick. Diagnosis + fix [GO]: find where the chance of a direct shot is valued at a restart (`indirect` is already a field of the pending pass in `state.rs`), make it zero for the first touch of an indirect free kick, twin red then green, SIM bump, the full kit.
3. **Shots blocked** (engine 37,4%, real 24,9%; `L0-CALIBRATION.md`, "Every metric as an effect, again at SIM 262"). Diagnosis [GO]: who blocks, from how far, at what angle, how many men between shooter and goal, against StatsBomb's freeze frames (`probes/statsbomb_defending_shape.py`). Fix [ASK].
4. **Goals a match** (2,10 → 1,77 at SIM 262). Diagnosis [GO]: which step of the chain lost them (shots, on target, saves), SIM 261 → 262 side by side. **Never tune a number to bring goals back** (A5-bis); a fix only through a cause, [ASK].
5. **The tactic: High defends no higher than Mid, every tactic narrower than real** (`L0-CALIBRATION.md`, "The tactic as a cause"). Diagnosis [GO]: block depth and width by tactic, against the real. Fix [ASK].
6. **The preventive marking** (the back line, when its side has the ball, keeps goal-side of the opponents' forwards left up: real median 5,3 m / 45,4% within 5 m, engine 7,6 m / 25%). [ASK]: a proposal waits for the maintainer's yes. Question: A) the defenders value the place goal-side of the nearest forward left up as part of the place they hold (Consigliata: it is an off-ball value, no new act); B) a new off-ball act "mark preventively"; C) not now.
7. **The audit of hidden dice** (`HANDOFF.md` §4 point 5). [GO], one finding per order: a tie broken by list order, a choice that depends on the frame, a number without a source; each with its twin and SIM. Find them with a read-only order first (a list with file:line), then one order each.
8. **L1, the other screens into `ds-screens`** (the table, the squad, the board; ADR-131). [GO]: moving code, no behaviour, the screens' tests green.
9. **L1, the open rings** (the plan on the estimated opponent; the moment of substitutions from the coach's roots; the agenda's principles). [ASK] each: they are doctrine.
10. **The body obstruction of a runner off the ball** (a new act, an off-ball contact, its fouls). [STOP]: a new mechanic, to be designed with the maintainer and Claude Code.
11. **Injuries switched on** (ADR-125, waits for `muscle_limit`'s verified source) and **the GUI's Exact experiment**. [STOP].

Requests from the maintainer (design session, messages in the inbox) **come before the plan**: a design request becomes a `tier design` order at once; a message that changes priorities wins over this list.

## What to write in `target/opencode-orders.md`

The row of each order: `| NNN | open | **<a short title in Italian, under 60 characters>** <the order's text, from here, with "tier 2" or "tier design"> |`. The text must name: the branch `oc/NNN` from `origin/main`, the files, the twin, the commands, what to report. Copy the order's paragraph from this plan; add what changed since (the SIM number, a file moved). The bold title is what the maintainer reads on his phone and in the session's name.

## The register

After every merge, one line in `context/HANDOFF.md`'s Register: date, order, commit hash, SIM/SEASON, the measure in one line ("SIM 264: 21/24, own-third forward 41% (real 64%)"). Claude Code reads it when it comes back.
