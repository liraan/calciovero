# Plan — close L0

**Goal (maintainer, 2026-11-13):** complete L0 in this session, with a solid and tested base, before L1.
**Method (maintainer):** (1) the task's skeleton; (2) step by step, each step calibrated and filtered through *real match* and *moon*; (3) at the end the tests, then fine calibration with the maintainer; (4) task completed, move to the next.

**Definition of L0 finished** (`doctrine/_index.md`): a playable, saveable, reloadable, deterministic friendly in which every event has a readable cause.

**Every step:** SIM_VERSION, golden, CHANGELOG-SIM, P1 and twin tests, green gates, bookmark, push. Measure on 30 seeds (42-71) compared with the real; the *real match* filter: would a fan recognise it? the *moon* filter: what does it indicate, beyond the letter?

## The real state and what remains (rewritten 2026-11-15, after the recheck `L0-AUDIT.md`)

**Maintainer's mandate (2026-11-15):** complete L0 in five phases: recheck, update, the missing football, fine calibration (Claude Code's job from now), closure with the test match. L1 does not open before.

**Done:** steps 1-9; in 10, families 10a, 10b, 10c, 10g; 10d, 10e and 10f partly; the recheck (phase 1) and the update of the documents (phase 2). The engine is at `SIM_VERSION` 114 (448 tests).

**Phase 3, the missing football, in this order** (each entry with its own `SIM_VERSION`, the twins, the golden on glibc and musl; the measure on the 42..101 window only when a decision on metrics is needed, not as a closing ritual — RULES C2, 2026-11-20):

| # | Entry | Depends on | First action |
|---|---|---|---|
| 1 | **done (115)** — The minimum memory of what has been seen: the last glance (ADR-034, MD-40) | — | for each player, where he saw each other at his last glance; in the save and in the hash |
| 2 | **done (115)** — The scene only from the cone and memory (OI-106) | 1 | the anti-leak test, red; then `rank`, `loose_rival_cm`, `cutters` from memory |
| 3 | **(c) done (116, from memory); (a) open, OI-108** — ADR-062 (a) and (c): the breadth of attention as `vision`, the line read from the last glance (sources in OI-104, `SOURCES.md`); remeasure offside and balls going out (OI-98, OI-100) | 1, 2 | the twin on `vision` |
| 4 | **done (117)** — Extra time and final penalties (Laws 7 and 10, 2026/27 text), when the competition asks for them; the coin toss as a match input (approved 2026-11-15) | — | a `Match` of a cup tied at the end: extra time, then the series |
| 5 | **done (122); courage in the wall remains, OI-109** — The wall: the sum of bodies, each chooses whether to join and where, stays or turns according to courage (OI-105) | 8 (courage) | Law 13's distance and the metre from the wall |
| 6 | **substitutions done (118); in-match instructions and ADR-059 step 3 open** — The opposing coach reacting during the match (ADR-059 step 3, then substitutions and instructions from the state) | ADR-059 step 3 | step 3: quick instructions and transitions |
| 7 | **blocked, OI-110** — The knock that takes a player off: `Injury` emitted from contact force, `injury_proneness` with its consumer | — | the source (UEFA study, Ekstrand) and the measure of contact in the duel |
| 8 | **courage and composure done (119)** — The clouding factors: clear-headedness, courage, aggressiveness (OI-70, ADR-057) | — | courage as a fixed root, with the twin |
| 9 | The open causes of realism: OI-102 (the second man in the air), OI-103 (protection and dribbling), OI-64 (the body versus the ball), 10d (the goalkeeper positioning, coming out), 10e (the timing of the jump), ADR-057's table | — | one at a time, the cause in real football before the code |

**Phase 4, fine calibration:** first two doctrine proposals to the maintainer (RULES A6, calibration to Claude Code; RULES A5-bis with the three grades of decision 5), and wait for his ok; then every grade 3 parameter (356 out of 381, `L0-AUDIT.md` §7) towards grade 1 or 2, the measure on the calibration window with the bands written beforehand, every out-of-band metric with its cause or its OI; the table in `L0-CALIBRATION.md`.

**State at 2026-11-15:** phases 1-5 carried out; L0 closed, awaiting the maintainer's test (`STATE.md`, "For the maintainer"); what remains is in OI-64, OI-100-OI-112.

**Phase 5, closure:** the final measure (step 11), the golden on glibc, musl and where possible Windows, macOS, ARM64 (OI-99; ARM64 also in CI, decision P), the duration of a match on one core, the maintainer's test match. **When L0 closes (decision L of 16 November):** at least 16 metrics out of 22 in band (`L0-CALIBRATION.md`), and every out-of-band metric with its cause written and its OI; the rest of realism continues afterwards, without blocking (decision M: complete first, then perfect). Then the maintainer's test match; L0 is closed after his ok. **After L0:** the 2.5D view (decision R, `context/plans/GUI-DESIGN.md`), then L1 (`GAME.md`).

---

*Below, the history of the plan as it was, for reference.*

## Real references (per match, both teams)

Goals ~2.7 · shots ~25 · on target ~9 · corners ~10 · fouls ~22 · yellows ~4 · reds ~0.15 · penalties ~0.3 · passes ~900-1,000 · throw-ins ~40 · crosses ~35 · offsides ~4.

## The steps

| # | Step | What | Done when | Status |
|---|---|---|---|---|
| 1 | **The defence thinks** (ADR-052 d) | every defender chooses the act that removes the most danger: closing on the carrier, marking the man, holding the space of the structure; danger is the quality of the chance for the opponents | goals and shots return towards the real without weights per act | **done** (68) |
| 2 | **The attack without the ball thinks** | making oneself available and attacking depth are worth the space they open (lines, half-spaces, width), not a weight | the `offer`/`run` weights disappear, the move stays | **done** (69) |
| 3 | **Sweep, chip, other post** | the sweep, the chip (on the goalkeeper off his line) and the shot at the other post judged with the same measure | via `clear_salience` and `other_side_factor` | **done** (70) |
| 4 | **In the air** | the header from a cross and from a lofted ball (in the box it is a shot, behind it is a clearance), the aerial duel, the goalkeeper coming out on the cross; roots `heading`, jump | crosses become chances and corners | **done** (71) |
| 5 | **The carrier responds** (ADR-042 c) | protecting the ball, dribbling; root `dribbling` | dribbling and protection recognisable (twins) | **done** (72) |
| 6 | **Fatigue** | consumed by running and sprints, slows and blunts, partly recovered at half-time; root `endurance` | the second half is recognisable | **done** (73) |
| 7 | **Real set pieces** | the taker is chosen by the team (the best kicker nearby), free kick and penalty kicked like shots, corner like a cross | set pieces produce chances | **done** (74) |
| 8 | **Repertoire test** | every gesture in the catalogue appears at least once in the 30 seeds | green test, every absence explained | **done** (76) |
| 9 | **The playable friendly** | from the command line: choose the eleven and the intention (high/medium/low block, width), watch the match, save, reload, and at the end read *why* you conceded | the maintainer plays a friendly | **done** (first form: to be played) |
| 10 | **The complete engine** (maintainer, 2026-11-13: *"first complete the engine, then realism; numbers always derived from abilities, never invented"*) | every gesture in the catalogue with its full form, in the families below (10a-10h); no statistic looked at | every row of `ACTIONS.md` ✓, the repertoire test without declared absences, and every characteristic with its consumer, its twin and its row in the table of the return from real football (ADR-057, `CHARACTERISTICS-AND-ABILITIES.md` §8) | next |
| 11 | **Derived realism** — in progress (87: the shot on the run, across the body, tired: on target 95% → 64%; 88: the shooter accounts for his own shot and aims better, 80%: the remaining cause is one he cannot foresee, the ball not glued to the foot; 89: the ball touched, not carried (ADR-053): duels won 8 → 23, goals 3.3; shots on target stays 70%, goals + saves, its cause is elsewhere; 90: the shooter estimates his base error as he reads the match; 91: the shot is a spread, the contact chooses where, ADR-054: on target 51%; 92: the cross is low too, as in the real definition; 93: the ball won taken where it is, from the first control; 94: the carrier retouches the ball within his reach; 95: every choice has a when, keeping the ball for the better moment, ADR-056; 96: the pass on the run, the goalkeeper reading the cross; 97: the ball in the air read where it comes down, from the kick; 98: the sweep where his team arrives first; 99: the rolling ball taken on its trajectory; 100: Law 10 for every ball) | only now: 30 seeds against the real, and for each distance the cause in the players' abilities, never an adjusted number (ADR-052 note) | the maintainer plays and approves, L0 closed | |

### Step 10, the missing families (from `ACTIONS.md`)

| | Family | Gestures |
|---|---|---|
| 10a | **The pass in its types** — done (79, 80) | the through ball (into the space ahead of whoever attacks depth), the switch of play, the cross as a choice; the carry with its velocity (dribbling) and its direction |
| 10b | **Thinking whole** (ADR-052 e) — done (81, 82) | vision (how many and how far he sees), anticipation (how far ahead he imagines), creativity (the options few would see), concentration (the clouding factor that fades) |
| 10c | **Off the ball** — done (83, 84) | covering and the run back, the interception as a choice (entering the line), the deflected pass, making oneself available reading the free line; discipline and generosity (work rate) |
| 10d | **In goal** — partly (85: the hands and the throw; open with the missing cause: positioning at the moment of the shot, the depth read, coming out on the pass) | the position read (not a rule), ready or not when the shot starts (concentration), coming out as a choice also on the through ball and the cross, the clearance with hands and with feet |
| 10e | **The body** — turning done (86); the timing of the jump open | turning (joint mobility), the timing of the jump |
| 10f | **The coach in the match** — substitutions done (planned beforehand, made at a stoppage); changing the plan during the match stays for L1 | the substitutions |
| 10g | **The referee drawn** — done | present in the 2D view, without occlusion |
| 10h | **The pieces L1 will use immediately** (maintainer, 2026-11-15), after the rest of step 10 | (a) extra time and final penalties (IFAB Laws 7 and 10): who takes them and in what order is chosen by the team, the goalkeeper reads as in the match, no dice; a golden with a cup match tied at the end; (b) the wall on free kicks (Law 13: the distance; the three attackers outside the wall if the text in force provides for it); how many men and where the defence derives them, proposed to the maintainer before writing it; (c) the opposing coach reacting during the match (substitutions and instructions from the state: fatigue, cards, score, minute), an ADR proposed, after ADR-059 step 3; (d) the knock that takes a player off (the `Injury` event without a producer), an ADR proposed on the measurable fact that brings it, with the source; the stop and the return are L1 |

## Step 11 — the measure (SIM_VERSION 76), to be resumed with the engine complete

Thirty matches, seeds 42-71, the default team (medium block, normal width).

| per match, both teams | Calcio Vero (seeds 42-71) | real match (order of magnitude) |
|---|---|---|
| goals | 7.1 | 2.7 |
| shots | 73.7 | 25 |
| shots on target | 55.4 | 8.5 |
| saves | 56.4 | 6 |
| corners | 16.4 | 10 |
| fouls | 22.1 | 24 |
| yellows | 8.6 | 4.5 |
| reds | 0.5 | 0.15 |
| offsides | 2.5 | 4 |
| passes | 1372.5 | 900 |
| successful dribbles | 22.8 | 15 |
| duels won | 7.4 | 30 |
| crosses | 12.7 | 35 |
| aerial duels | 3.3 | 35 |
| penalties | 0.2 | 0.3 |
| throw-ins | 50.7 | 45 |
| sweeps | 75.4 | 40 |
| blocked shots | 8.5 | 7 |
| interceptions | 153.4 | 20 |
| pass completion % | 90 | 82 |
| stoppage (minutes) | 15.8 | 7 |

**What is already close to the real:** fouls, penalties, throw-ins, blocked shots, dribbling, pass completion percentage (a bit high), the 10% conversion of shots.

**What is not, and the cause to look for** (maintainer's method, 2026-11-13, ADR-052 note, RULES A5-bis: statistics are derived from abilities, not adjusted; no number is chosen by looking at the statistic it produces):

| # | What | The cause to look for (in how players perceive, think, move) |
|---|---|---|
| 1 | **They run too much** (13.2 km per match, a third of the time above 4 m/s, against 10-11 km and 15%): they finish tired at 0.9 — **done (78)**: the body on professionals' values, the diagonal, the braking, the chosen stride; now 9.5 km, 60/26/9/3/1%, shots 29 | nobody chooses the stride: every run is at full speed. The player must choose how much to run as he chooses where (ADR-052): running if arriving first is worth it, walking if not |
| 2 | **Too many shots** (64 against 25), too many goals (8 against 2.7) | the value of keeping the ball is not yet derived by the engine (ADR-052 note, point 3: how often a possession from there ends in a goal in the engine's matches); then, if they remain too many, what the shooter does not see |
| 3 | **Too many shots on target** (91% against 34%) | the shot's error (`kick.json` `error_ref_rad`) is arbitrary: it must be founded on studies of football precision |
| 4 | **Few duels won** (7 against 30), many interceptions | the defender seldom challenges; a lost pass is counted as an interception (definition to be aligned with the real) |
| 5 | **Few crosses and aerial duels** | the value of the space in the box (follows 2); who goes on the high ball |
| 6 | **Long stoppage, many yellows** | follow 2; the seconds per event and the threshold of recklessness must be founded on the regulations and on refereeing data |

**The order:** 1 done (78); then the source of the shot's error (86% on target against 34%), then the derived value of possession; measuring after each one, without retouching.
