# L0 — fine calibration (2026-11-15)

**What it is.** Phase 4 of the maintainer's mandate of 2026-11-15: the engine measured against real football, metric by metric, with its band and, for every out-of-band metric, the cause in the model or the OI looking for it. No number has been tweaked to fall back into a band (RULES A5-bis).

## How it is measured

- **Tool:**
  ```bash
  cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101
  ```
  Calibration window 42..101 (60 matches), test teams, medium block and normal width. It is not a statistical number: the band is already the dispersion of the real match (decision Y), the window only serves to reread the same match several times and to compare different measurements. **It is not part of the closing checks** (RULES C2, 2026-11-20): it is run when a decision on metrics is needed, not at every change.
- **Reference:** Serie A 2017-18, 380 matches, Wyscout (Pappalardo et al. 2019, *Scientific Data* 6, 236; CC BY 4.0), per match and for both teams.
- **Engine:** `SIM_VERSION` 248 (in code, perceived reception and header-pass fix); 16 of 20 covered with the DD-122 envelope, 13 of 20 with Mid/Normal alone on 42..101 (section "The measurement of 248"; the 380-seed season measure is pending). Before: `SIM_VERSION` 247 (headed-clearance bug), 16 of 20 covered with the DD-122 tactical envelope (60 seeds), 12 of 20 with Mid/Normal alone on 380 seeds (section "The measurement of 247"). Before: `SIM_VERSION` 245, 14 of 20 (section "The measurement of 245"); `SIM_VERSION` 244, 14 of 20 (section "The measurement of 244"); `SIM_VERSION` 243 (sixth audit/fix loop), 13 of 20 (section "The measurement of 243"); `SIM_VERSION` 242 (fifth audit/fix loop), 13 of 20 (section "The measurement of 242"); `SIM_VERSION` 241 (fourth audit/fix loop), 13 of 20 (section "The measurement of 241"); `SIM_VERSION` 240 (third audit/fix loop), 13 of 20 (section "The measurement of 240"); `SIM_VERSION` 239 (finding without DD), 12 of 20 (section "The measurement of 239"); `SIM_VERSION` 238 (DD-116/117), 12 of 20 (section "The measurement of 238"); `SIM_VERSION` 237 (DD-113/114/115), 11 of 20 (section "The measurement of 237"); `SIM_VERSION` 236 (DD-112), 12 of 20 (section "The measurement of 236"); `SIM_VERSION` 235 (DD-110), 12 of 20 (section "The measurement of 235"); `SIM_VERSION` 234 (DD-108), 12 of 20 (section "The measurement of 234"); `SIM_VERSION` 233 (DD-106), 12 of 20 (section "The measurement of 233"); `SIM_VERSION` 232 (DD-105), 12 of 20 (section "The measurement of 232"); `SIM_VERSION` 231 (DD-104), 12 of 20 (section "The measurement of 231"); `SIM_VERSION` 230 (DD-103), 13 of 20 (section "The measurement of 230"); `SIM_VERSION` 229 (DD-102), 13 of 20 (section "The measurement of 229"); `SIM_VERSION` 228 (DD-101), 13 of 20 (section "The measurement of 228"); 227 (DD-100), 13 of 20 (section "The measurement of 227"); 226 (DD-99), 13 of 20 (section "The measurement of 226"); 225 (DD-98), 13 of 20 (section "The measurement of 225"); 224 (DD-97), 14 of 20 (section "The measurement of 224"); 223 (DD-95), 15 of 20 (section "The measurement of 223"). History: 195 was 4 of 22, 192 (DD-52/ADR-110) 6 of 22. The "10 of 22" / "9 of 22" count previously written for 188 was wrong (three rows marked in band were out of band). SIM 189 (DD-49) is shelved on branch `sim-189-first-time`. 187 (DD-47) was 6/22 with saves 14.65. 185 moved `Threats` from `ds-match` to the orchestrator with identical arithmetic and no new measurement. The historical table below is the last row-by-row measurement of **171** (6 of 22), left as a comparison: its causes and OIs still hold where they have not been closed. SIM 167 (possession is movement) and SIM 168 (scouts only, identical golden) do not change the count. Measurement history: at 168, after ADR-084 and ADR-085 (goals 4.80, passes 1237, aerial duels 10.82, throw-ins 17.87, 6 of 22); at 166, the loose ball keeps its speed and keeps rolling (goals 5.22, passes 1254, aerial duels 10.62, throw-ins 18.08, 6 of 22); at 165, the ADR-071 amendment on the off-ball place read by the player (goals 5.22, aerial duels 10.85, throw-ins 18.27, 6 of 22); at 164, OI-102's choice C (ADR-081): goals 5.25, aerial duels 11.02, 6 of 22; at 163, dead balls and the taker chosen by role (DD-21, ADR-080): goals 5.20, aerial duels 10.82, 6 of 22; at 154, the off-ball position (ADR-071): 9 of 22; at 151, 11 of 22; at 147, small steps (ADR-069): goals 2.95, throw-ins 25.9, 11 of 22; at 141, the knock forcing a substitution (ADR-066): 12 of 22. Calibration is frozen until the behaviors are right (decision BK). The measurements of 116, 117 and 118 are row-by-row identical: 117 and 118 change only cup matches and teams with the reacting coach. **SIM 170** (pressure re-tests the carrier's control, ADR-086) was not measured separately: the 42..101 measurement was made at 171, when OI-100's angular defect called for a metric decision, not a closing ritual (RULES C2).
- **The band (amended on 2026-11-29 by DD-121):** range = union of the intervals `[meanᵢ − SDᵢ, meanᵢ + SDᵢ]` declared by the sources; with a single source it coincides with the real mean ± one standard deviation of the 380 real matches. `cop` counts the sources containing the engine's value and is **diagnostic, not a diktat**: it imposes no choices or values on the squads; if a metric is out, the behavior is investigated with a real match and LUNA. **Its meaning (decision Y, maintainer, 2026-11-16):** L0 closes on the credibility of the single match: a real match can end 0-0 or 4-3, and the dispersion of real matches says what is credible. L1 will close on league averages, with the band on the error of the mean over a whole season, because season totals (goals, top scorer) show every deviation in the averages. The source is the same reference. It is a single rule for all metrics, taken from the dispersion of real football and not from the engine's values. The engine's chaos (about 1.5 goals between two runs differing by one bit, SIM 101) is inside this width.
- **Procedure for a poorly covered metric (maintainer, 29/11/2026).** (1) It is treated first as a **real bug**: follow the emission → event → count chain with `file:line` and fix the root cause with a guard. (2) If the chain is correct, analyze the **behavior of the players on the field** with a real match and LUNA: evaluation and action are **always the on-field player's**, the same man who reads the scene and chooses how to act — not the engine's, the report's or a tool's; not a weight or a threshold. **Tactics matter**: before attributing a gap to the player, hold the instruction fixed and compare with the same match with **average tactics** (`Intention::default()` = `BlockHeight::Mid` + `Width::Normal`, `ds-model/src/squad.rs:46-81`, already applied to both teams by `match_fixture` and `Choices::default()`), then with a variant (high/low, narrow/wide) at the same seed. DD-122 generalizes the comparison: the engine produces a **tactical envelope** `[min, max]` over the fixed grid `block ∈ {high, mid, low} × width ∈ {narrow, normal, wide}` applied to both teams, and it is compared with DD-121's real interval. The Mid/Normal value is measured on **380 seeds (one season)** to match the real sample; the envelope stays at 60 seeds for cost (9 × 380 matches are too many for a variance indicator). The engine's statistics **are not a source**: they are engine measurements; real sources do not declare block/width per match, so tactical variance stays declared, not invented. Block, width, pressing and roles shift team averages: they are tendencies, not imposed acts. Tactics give **tendencies**, not imposed acts: if only the tendency changes, the cause is style, not ability or rule. (3) If behavior and tactics are also correct, declare the definition or source cause and leave the row uncovered. **Never correct numbers for numbers** (A5-bis): no value is chosen to fall inside the range.
- **Not comparable:** crosses, interceptions and the two stoppages (T14-bis). The Wyscout and engine definitions differ (`ds-reference`, table note).

## The dossier of sources (DD-96, ADR-116)

The reference is not tied to a single provider: `L0-match/reference/bundle.json`
declares, metric by metric, the real sources that describe it. DD-121 amends
the original formulation: **no source is absolute truth**; all
contribute only their extremes (`range` = union, `cop` = sources that
contain the engine). A new source enters as data (and, for a new format,
a reader in `ds-reference`), without a new ADR and without touching the engine. The
filter stays real match + LUNA: a team total can be a cross-check
(`football-data.json`), not the truth about a choice. Gray-area sources
have a separate file and exact Credit in `L0-match/reference/CREDITS.md`, so
a removal request is resolved by deleting a single file.
`ds-reference bundle` flattens the dossier and `compare` reads `comparable`
and `note` from the reference with fallback to the enum. The current dossier contains
only Wyscout 2017-18: numbers, bands and in-band count do not change.

## The two filters and the puppet test (maintainer, 2026-11-19)

- **Real match** = comparing what is seen in the game with what would be seen
  in a real match, noting the differences and from there understanding what to improve.
- **LUNA** = not stopping at the finger: expanding the perspective and looking at the bigger
  picture the facts point to (the sage points at the moon, the fool looks at the finger).
- **Goal (maintainer, 2026-11-19):** not 22 beautiful, orderly puppets on the field,
  but 22 beautiful, orderly players **because they themselves know what to do in every
  field situation**: each with his training history, his abilities and
  his evolved football cognition. Order must be read as an **effect** of
  cognition, not imposed from outside as a cause. That is why ADR-071 (the off-ball
  place weighted by discipline) is the first negative jump of the bisection:
  more external order, less football.
- **Puppet test — acceptance criterion for every cause.** In the same
  scene, change only the player's reading (or understanding, or ability): if
  the act does not change, the player was not deciding, he was obeying a
  form; if it changes, he was playing football. The twin tests already present
  (`swapped_wide_men_strike_with_the_feet_they_have`,
  `a_teammate_he_knows_yields_the_loose_ball`) are this criterion applied to the
  foot and to understanding; they count as a gate of the goal, not just as regression.
- **Sequence rule:** every cause must pass **both** the puppet test
  **and** the measurement on the same 60 matches. A cause that raises the metrics but
  leaves the act unchanged when the reading changes is a more orderly puppet
  and must be rejected. The threshold (22 of 22 since 2026-11-24, `context/STATE.md`) remains the measure; the final judgment is the
  look on the field: *does one see a player who has played thousands of hours?*

## The onion (maintainer, 2026-11-19)

The match is an onion, and the LUNA filter is the way to look at it: **what is
seen is the whole onion** (the *real match*: the comparison with a real
match is made on the whole, not on a single row); inside there are layers, each
a factor shaping it. Stopping at the surface is looking at the finger; following
the layers to the core is looking at the moon.

The layers are the ones the project already has, from innermost to outermost
(`BEHAVIOURS.md`, `STRUCTURE.md`: dependencies flow inward — it is not
a new hierarchy):

| Onion layer | Factor | Where it already lives |
|---|---|---|
| **Core** — the player's cognitive football training | how football is played: purpose, measure of the game, ball/space/time, reading the opponent | Layer 1, ADR-052; abilities and years of training in the latents |
| **Roles and pairs** | who occupies which space; understanding, complementary movements, division of tasks | Layers 2 and 3, ADR-071, ADR-073, ADR-074 |
| **Tactics** | the board coordinating team movements, shifting zones, adding responsibilities | Layer 4 (AL, AG, AO, AP), ADR-070 |
| **The world** | coach, staff, training, club, fans, media | L1-L3 (season, career, meta): the context feeding the onion from outside |

**The three criteria read together with LUNA.** The onion is built from the core
outwards, but every outer layer is **read** by the core, not imposed on
it: the form gives the zone from which the player looks (ADR-071 §1), the coach
gives responsibilities the player weighs with his discipline, understanding makes
it possible to predict the mate without a script. This is the difference between imposed order
(puppet) and order-as-effect-of-cognition (the goal). A layer that
replaces the core's reading with a point or a script is a puppet,
even if the onion is orderly.

**Sequence rule of causes — from the core outwards.** Fix
the core first (the player who knows what to do), then the layers that
wrap it in turn; do not put tactics or discipline to mask a core that
does not read. This is the moon of the bisection: ADR-071 (off-ball place, an outer
layer imposing the point) is the first negative jump 12/22 → 9/22; OI-102
(the second man not reading the high ball) is damage to the core and comes
first. Every cause must be located in the right layer and pass the puppet
test (does the core still decide?) **and** the measurement on the 60 matches.

## The demo, the simulation and the feel of a real match (maintainer, 2026-11-19)

In the end it is a **simulation game**, and that is the moon under the demo. The demo
has sketchy parts, because entire layers of the onion are not yet
developed in the game (the L1-L3 world — career, club, fans — is context,
not required in L0). But being a demo does not change the product's nature: the
**feel of a real match** is not a special effect to polish, it is
the outcome of the model running. The doctrine says so (`00-foundations.md` §4-5:
determinism by construction, no dice, outcomes from local and emergent
transitions of the actors): here a match is not acted out, it is simulated.

The constraint is not the completeness of the layers nor polishing, it is the quality of the
core. An outer layer can be rough — a simple board,
initial understanding, a basic form — without the match looking false,
as long as the core reads: 22 players choosing from what they see, with their
abilities, from whom order on the field **emerges**. If the core is a
puppet, no finishing of the outer layers restores the feel of
simulation; if the core reads, even a demo with sketchy layers is watched
as real football.

It is the final judgment already written above (*does one see a player who has played
thousands of hours?*) stated in simulation terms: **the measure is the feeling
the model produces, not completeness nor showmanship**. The 60 matches and the
threshold (22 of 22) measure that feeling; the puppet test guarantees it.
A puppet behavior is not justified by saying "it's only a demo": in
a simulation game that is exactly what cannot happen.

## The table

| Metric | Real | ± | Engine 171 | Band | Inside? | Cause or OI |
|---|---|---|---|---|---|---|
| goals | 2.68 | 1.65 | 5.07 | 1.03–4.33 | no | OI-100: since 163 free counters and better feet (to be calibrated at L3); the shot is too accurate |
| own goals | 0.10 | 0.31 | 0.85 | 0–0.41 | no | OI-100: since 132 the clearance under pressure deflects more; to be watched |
| shots | 24.60 | 5.46 | 32.35 | 19.1–30.1 | no | OI-100: too many shots, from the passing and counter chain |
| shots on target | 8.69 | 3.22 | 13.20 | 5.5–11.9 | no | ADR-087/DD-27 brought the target under 11 m from 96% to 54,6% (real 46%) without touching the count; still too many shots overall. `ds-reference` counts shots blocked off target, as Wyscout and StatsBomb do |
| penalties | 0.33 | 0.56 | 0.03 | 0–0.89 | yes | — |
| passes | 887.7 | 122.8 | 1254.63 | 765–1011 | no | OI-100: too many passes, and too many intercepted (157 per match); `ds-reference` also counts intercepted passes, which the engine tells only as `Interception` |
| successful passes | 739.2 | 124.8 | 1009.67 | 614–864 | no | OI-100: too many passes overall, with a completion rate below the real 83,3% |
| aerial duels | 38.14 | 12.98 | 10.52 | 25.2–51.1 | no | OI-102: cause found and implemented in SIM 164 (ADR-081, choice C), remeasured at 166: the drop point read from both sides and the true rank; the count stays low (10.82 → 11.02 → 10.62 → 10.52), the cause is closed but the OI stays open on the gap |
| ground duels | 182.6 | 27.5 | 207.30 | 155–210 | yes | — |
| successful dribbles | 16.03 | 5.67 | 27.92 | 10.4–21.7 | no | OI-103: since 137 the carrier attacks the man in 35% of contacts (Wyscout 18,6%) |
| fouls | 26.00 | 6.69 | 14.93 | 19.3–32.7 | no | OI-114: since 131 the defender wins more challenges, and a won challenge is not a foul (ADR-042 §4) |
| yellows | 3.97 | 1.96 | 5.87 | 2.0–5.9 | yes | — |
| reds | 0.24 | 0.49 | 0.07 | 0–0.73 | yes | — |
| corners | 10.30 | 3.58 | 18.05 | 6.7–13.9 | no | OI-100: the chain of too many shots |
| throw-ins | 42.72 | 8.92 | 19.20 | 33.8–51.6 | no | OI-100: doubled since 127 (3.85) with the rebound; in real football 21,5% follow a clearance, 19,7% a touch, 31% a duel, 24% a misplaced pass (Wyscout); in the engine a duel almost never sends the ball out and passes rarely go wrong. DD-83 (RUN 76): no change; the 31,2% is temporal proximity, not causality, and does not compare with the engine's 2,6%; the cause remains unknown |
| goal kicks | 17.15 | 4.20 | 20.07 | 13.0–21.4 | yes | — |
| free kicks | 29.45 | 6.81 | 20.48 | 22.6–36.3 | no | OI-112: probably a counting issue |
| offsides | 4.26 | 2.40 | 8.10 | 1.9–6.7 | no | OI-098 / OI-104: the line is read with exact positions, the perception error is not yet built |
| clearances | 29.53 | 8.65 | 55.92 | 20.9–38.2 | no | OI-100: the headed clearance remains a rule (ADR-064, step 2) |
| saves | 9.37 | 3.37 | 18.85 | 6.0–12.7 | no | OI-100: too many saves follow too many shots on target |
| stoppage, first half (min) | 1.49 | 1.35 | 5.54 | 0.1–2.8 | no | OI-101: the engine adds all the time lost, referees about half (source in the OI) |
| stoppage, second half (min) | 4.08 | 1.61 | 4.51 | 2.5–5.7 | yes | — |

## The measurement of 208 (2026-11-25)

Law 7.3 stoppage time (OI-101).

| metric | 207 | 208 | real | cause | bug or tuning |
|---|---|---|---|---|---|
| stoppage_first_half_min | 6.86 | 3.75 | 1.49 ± 1.35 | 20 s at every foul, which is not time lost (fixed); cards and time-wasting without a measured tolerance remain | bug fixed; the rest open |
| stoppage_second_half_min | 6.75 | 5.40 | 4.08 ± 1.61 | same | in band |
| ground_duels | 211.8 | 201.2 | 182.6 ± 27.5 | shorter times | in band |

**In band: 208 → 14 of 22.**

## The measurement of 222 (2026-11-27, opencode)

Same command and bands as 221. One bump only: DD?-88 removes the `line_in_sight`
gate on the pass. Raw Wyscout: 1.620 offsides over 380 matches
(4,263 ± 2,397, the band); 1.327 (81,9%) have a pass from the same team
within 5 s and in 93,1% of them the offside event falls exactly
on the pass endpoint. The dump has no defender positions, so it does not
measure the line: the story "pass to the receiver, then flag" is
supported, the line's geometry is not.

`offside_to` already read Law 11 from perceived positions (last gaze
extrapolated) with the eye threshold of 8 mrad (ADR-062 (b)). The gate
added that the two deepest defenders had to be in `motion` in
that tick, otherwise the pass was worth zero: a second veto on the choice, not
a perception gate — the whistle comes from real positions
(`referee.rs:466-509`). ADR-062 (c) (line read from the last gaze
outside attention) is not implemented and would require a freshness threshold
that no source gives: I did not add it (A5-bis).

**15 of 20 comparable in band** (were 11). Entering the band: `offsides`,
`clearances`, `goal_kicks` and `free_kicks`; `goals` leaves. `aerial_duels` 8,22
against 38,14 ± 12,98 stays out and this is not its cause (OI-100).

| metric | 222 | 221 | real | note |
|---|---|---|---|---|
| goals | 5.28 | 4.73 | 2.68 ± 1.65 | out by 0,95, not tuned |
| own_goals | 0.30 | 0.27 | 0.10 ± 0.31 | in band |
| shots | 29.10 | 27.27 | 24.60 ± 5.46 | in band |
| shots_on_target | 9.85 | 8.55 | 8.69 ± 3.22 | in band |
| penalties | 0.15 | 0.20 | 0.33 ± 0.56 | in band |
| passes | 1193.28 | 1143.52 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1079.88 | 1064.23 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 8.68 | 6.90 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 8.22 | 4.75 | 38.14 ± 12.98 | out, OI-100 |
| ground_duels | 159.70 | 156.70 | 182.63 ± 27.54 | in band |
| take_ons_won | 19.03 | 18.55 | 16.03 ± 5.67 | in band |
| fouls | 22.03 | 21.05 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.52 | 2.28 | 3.97 ± 1.96 | in band |
| red_cards | 0.42 | 0.22 | 0.24 ± 0.49 | in band |
| corners | 7.67 | 8.85 | 10.30 ± 3.58 | in band |
| throw_ins | 22.75 | 21.40 | 42.72 ± 8.92 | out, OI-100 (RUN 76) |
| goal_kicks | 16.38 | 10.85 | 17.15 ± 4.20 | in band |
| free_kicks | 26.77 | 21.32 | 29.45 ± 6.81 | in band |
| offsides | 6.17 | 1.52 | 4.26 ± 2.40 | in band, DD?-88 |
| clearances | 25.67 | 19.82 | 29.53 ± 8.65 | in band |
| interceptions | 70.18 | 49.13 | 89.86 ± 13.97 | not comparable |
| saves | 5.08 | 4.35 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 2.73 | 2.57 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 6.21 | 5.60 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

DD?-89 closed without change (RUN 83): `clearances` 25,67 and `corners`
7,67 are in band on 222, the raw reproduces 11.222 Wyscout clearances
(29,531579 ± 8,650923, `eventId 7 / subEventId 71`) and 78,6% of the predecessors
within 5 s are from the other team. The dump records neither pressure nor passing
options: it does not authorize changing DD-5/DD-8/DD-10. At the time still
open were DD?-91 (passes), DD?-92 (goals), DD?-93 (aerial duels) and DD?-94
(throw-ins): DD-93 closed in RUN 91 as a non-comparable Wyscout unit,
without touching ADR-081; DD-94 in RUN 92 with complete emission and no "out"
gesture. RUN 84:
the source reproduces 887,676 passes/m and 739,168 accurate/m (tag 1801,
83,27%); the engine counts the receiver's control outcome (`complete`,
interceptions always inaccurate), so accuracy is at least partly a
different definition; the raw's event-based chains (334,89/m, 2,65
passes/chain) are not comparable with the engine's tick-based ones. RUN 85:
goals have no counting bug (0 mismatches), but conversion is nearly
doubled (0,1814 against 0,1088 goals/shot) while shot volume is in
band; the labels preceding goals also precede shots not scored.
RUN 86: aerial duels have no lost slot (contenders in a `Vec`,
`Pending` consumed in the same tick) and correcting cross-tick would give at
most +0,43/match; the raw halves rows per player and the fraction
"contested" fraction depends on the matching window (19% at 1 second, 85% within 1 s).
RUN 87: every exit has its `ThrowIn`, the 16.235 raw throw-ins give
42,724 ± 8,921 with 0 duplicates and 99,6% follow `Interruption`; the dump does not
record the action that sent the ball out. Closure: DD-91 and DD-92 are
different definitions (accuracy tag, keeper placement and reach),
DD-93 a non-comparable Wyscout unit, DD-94 complete emission without an "out"
gesture: no number, threshold, window or golden touched (A5-bis).

RUN 96 adds a probe on the origins of the aerial duel, without model change:
of the 28.985 raw aerial rows, 45,3% follow another aerial row
within 5 s (the second row of the same duel); among the first rows,
high passes and crosses 31,1%, goal kicks 14,3%, free kicks 10,4%, corners
9,6%, throw-ins 4,6%. Engine side (493 duels over 60 seeds, 8,22/match):
`Pressure` 40,8%, passes 21,3%, clearances 9,3%, corners 8,7%, throw-ins 7,7%,
free kicks 5,3%, **goal kicks 0%**. The breakdown is a new measurement,
not a threshold: the engine never contests a goal kick and 40,8% of its
duels arise from a press, a category absent from the report. It does not authorize
changing ADR-081 (DD-93 closed) nor tuning radii or windows (A5-bis); it is
the evidence to bring to a new doctrinal DD, if one is opened.

RUN 97 adds a new source, still without model change. There is no
men's Serie A in StatsBomb open data: the 426 matches with 360 are World Cup,
Euro, La Liga, Bundesliga, Ligue 1, MLS and women's tournaments. I read the events
of the 35 men's La Liga 2020/21 matches that have 360: 839 shots (23,97 per
match), 111 goals, 227 saved, 203 blocked, 256 off, 15 posts, 4 saved off,
3 saved on the post, 20 wayward; 616/839 end_location have a z height.
Goal/(Goal+Saved) = 111/338 = **32,8%** (111/356 = 31,2% including posts and
saves on the post); shots on target 40,3%, goals/shot 13,2%. Comparisons: Wyscout
Serie A 2017-18 30,8% conversion, 35,3% shots on target, 0,1088 goals/shot;
engine SIM 222 53,6% conversion, 33,9% shots on target, 0,1814 goals/shot.
Shot selection does not explain the gap: it is the shot-on-target resolution
to audit as a possible bug (keeper and post geometry), not a threshold to
tune (A5-bis). The sample is another league and another season, so it does not
compare the same report event: it gives neither a new band nor a calibration.
The women's match `3835328` examined earlier (22 shots, 2 goals, 20% conversion)
had free frames with the keeper named and z height, but it is not enough to separate
geometry from definition: only two goals, frame instant not declared.

RUN 98 closes the shot audit without finding a counting bug. Goals from the
score (`engine.rs:18-21`), geometric `on_target`
(`ds-orchestrator/src/lib.rs:592-601`), goals only from actual crossing
(`ball.rs:220-230`), no double counting; `resolve_save`
(`ds-orchestrator/src/lib.rs:949-978`) is a deterministic threshold (ADR-035).
`L0-match/balance/save.json` declares the parameters "arbitrary, declared, to be
calibrated at L3 against real save rates (about seven shots on target in ten
are saved)": calibration has never been done, but choosing reach today by
looking at goals would violate A5-bis; besides, the `saves` row is already in band
(T11: 6,695 ± 2,823 against the engine's 5,08). I measured in a temporary
worktree, without touching the main tree, the only remaining state suspect
(T10 in `CODE-AUDIT.md`: the keeper is read one tick before moving): moving
`move_bodies` before `check_shot_crossing` (`state.rs:1013-1027`) leaves
**15 of 20** in band; goals 5,28 → 5,02 (still out, band up to 4,33),
conversion 53,6% → 49,1%, saves 5,08 → 5,83, shots on target 9,85 → 10,23,
throw-ins 22,75 → 20,57 (worse), aerial duels 8,22 → 8,10, passes +5.
T10 is a real ordering effect, but it is not the cause of the out-of-band rows:
it was applied later, with DD-95/ADR-115 and SIM 223, in the measurement below.
The five rows stay out of band with their causes, without tuning.

Golden L0 base/instructed/cup regenerated (cup seed 62 -> 78, hash
`78:24f14890…`); golden L1 `SMALL_GOLDEN` `0b00a6ad…`. Fixtures moved:
offside header 79 -> 48, level at 90' 53 -> 49, knock 42, shootout-
only 62 -> 78. The rewritten twin
`an_unseen_offside_line_does_not_take_the_pass_away` reads the same scene
with and without the two men in `motion` and demands the same pass value.

## The measurement of 223 (2026-11-27, opencode, DD-95/ADR-115)

Same command and bands as 222. DD-95 moves `move_bodies` before
`check_shot_crossing` in `advance_ball` (`state.rs`): the keeper is read in the
tick in which the ball crosses the plane, not the one before. No number,
threshold or reach changed (A5-bis).

**15 of 20 comparable in band**, as in 222. The same five rows stay out of band,
with causes already archived: `goals` 5,02 against
2,68 ± 1,65, `passes` 1198,93 against 887,68 ± 122,81, `passes_accurate`
1085,60 against 739,17 ± 124,79, `aerial_duels` 8,10 against 38,14 ± 12,98,
`throw_ins` 20,57 against 42,72 ± 8,92 (worse by 2,18 than 222).

| metric | 223 | 222 | real | note |
|---|---|---|---|---|
| goals | 5.02 | 5.28 | 2.68 ± 1.65 | out by 0,69, not tuned |
| own_goals | 0.27 | 0.30 | 0.10 ± 0.31 | in band |
| shots | 29.35 | 29.10 | 24.60 ± 5.46 | in band |
| shots_on_target | 10.23 | 9.85 | 8.69 ± 3.22 | in band |
| penalties | 0.12 | 0.15 | 0.33 ± 0.56 | in band |
| passes | 1198.93 | 1193.28 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1085.60 | 1079.88 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 8.37 | 8.68 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 8.10 | 8.22 | 38.14 ± 12.98 | out, OI-100 |
| ground_duels | 159.18 | 159.70 | 182.63 ± 27.54 | in band |
| take_ons_won | 19.38 | 19.03 | 16.03 ± 5.67 | in band |
| fouls | 22.15 | 22.03 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.77 | 2.52 | 3.97 ± 1.96 | in band |
| red_cards | 0.27 | 0.42 | 0.24 ± 0.49 | in band |
| corners | 8.00 | 7.67 | 10.30 ± 3.58 | in band |
| throw_ins | 20.57 | 22.75 | 42.72 ± 8.92 | out, DD-94 |
| goal_kicks | 15.78 | 16.38 | 17.15 ± 4.20 | in band |
| free_kicks | 26.45 | 26.77 | 29.45 ± 6.81 | in band |
| offsides | 5.65 | 6.17 | 4.26 ± 2.40 | in band |
| clearances | 24.75 | 25.67 | 29.53 ± 8.65 | in band |
| interceptions | 71.77 | 70.18 | 89.86 ± 13.97 | not comparable |
| saves | 5.83 | 5.08 | 6.70 ± 2.82 | in band (T11) |
| stoppage_first_half_min | 3.12 | 2.73 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.47 | 6.21 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Saves 5,08 → 5,83, shot-on-target conversion 53,6% → 49,1%: the gap
with Wyscout (30,8%) and StatsBomb (32,8%) remains, consistently with `save.json`'s
parameters declared arbitrary and to be calibrated at L3, never calibrated. Golden L0 and
L1 regenerated, seeds moved (cup 78 → 47, header 48 → 52, level 49 → 47).

## The measurement of 224 (2026-11-27, opencode, DD-97/ADR-117)

Same command and bands as 223. DD-97 amends ADR-042 §3 only for aerial
contact: `resolve_aerial` reads reach, arrival step and then the already existing
aerial strength, instead of strength alone. No new weight, threshold,
option or gesture: the order comes from data `aerial_contenders`
already computed and no number was chosen by looking at the band (A5-bis).

**14 of 20 comparable in band** (15 in 223). Out of band: `goals`
5,13 against 2,68 ± 1,65 (worse by 0,11), `shots` 31,02 against
24,60 ± 5,46 (29,35 in 223, above the upper limit of 30,06),
`passes` 1191,65 against 887,68 ± 122,81, `passes_accurate` 1080,05 against
739,17 ± 124,79, `aerial_duels` 8,55 against 38,14 ± 12,98 (8,10 in 223:
improves by 0,45 while staying below the lower limit of 25,16),
`throw_ins` 20,22 against 42,72 ± 8,92. The archived causes remain the
same: pass volume (DD-82), sideline exit not attributed by the
source (DD-94), aerial duel (OI-100), shot on target (RUN 98). None of
these rows was tuned.

| metric | 224 | 223 | real | note |
|---|---|---|---|---|
| goals | 5.13 | 5.02 | 2.68 ± 1.65 | out, RUN 98 |
| own_goals | 0.28 | 0.27 | 0.10 ± 0.31 | in band |
| shots | 31.02 | 29.35 | 24.60 ± 5.46 | out by 0,96, not tuned |
| shots_on_target | 10.33 | 10.23 | 8.69 ± 3.22 | in band |
| penalties | 0.25 | 0.12 | 0.33 ± 0.56 | in band |
| passes | 1191.65 | 1198.93 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1080.05 | 1085.60 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 8.63 | 8.37 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 8.55 | 8.10 | 38.14 ± 12.98 | out, OI-100 |
| ground_duels | 161.18 | 159.18 | 182.63 ± 27.54 | in band |
| take_ons_won | 20.00 | 19.38 | 16.03 ± 5.67 | in band |
| fouls | 22.17 | 22.15 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.68 | 2.77 | 3.97 ± 1.96 | in band |
| red_cards | 0.22 | 0.27 | 0.24 ± 0.49 | in band |
| corners | 8.30 | 8.00 | 10.30 ± 3.58 | in band |
| throw_ins | 20.22 | 20.57 | 42.72 ± 8.92 | out, DD-94 |
| goal_kicks | 16.13 | 15.78 | 17.15 ± 4.20 | in band |
| free_kicks | 26.68 | 26.45 | 29.45 ± 6.81 | in band |
| offsides | 6.15 | 5.65 | 4.26 ± 2.40 | in band |
| clearances | 26.42 | 24.75 | 29.53 ± 8.65 | in band |
| interceptions | 70.10 | 71.77 | 89.86 ± 13.97 | not comparable |
| saves | 5.87 | 5.83 | 6.70 ± 2.82 | in band |
| stoppage_first_half_min | 2.98 | 3.12 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.76 | 5.47 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Golden L0 and L1 regenerated, seeds moved (cup and shootout-only 47 → 115,
offside header 52 → 45, level at 90' 47 → 44). The twin
`the_man_who_gets_there_first_wins_the_air` holds the scene still and changes
only arrival and reach. The `shots` row went out of band as an effect of the
new aerial-duel resolution, not of a tuning: it must be investigated as a
possible bug before any adjustment (A5-bis).

## The measurement of 226 (2026-11-28, opencode, DD-99/ADR-119)

Same command and bands as 225. First part of T17: the throw-in is a throw with
the hands to a mate chosen by the taker, not a kick, and cannot score
directly (Laws 15 and 10). The fact lives in the thrower's scene and in the
`Pending` of his pass; there is no new number, threshold or gesture, and nothing
was chosen by looking at the band (A5-bis). The two twins change a single fact
with an identical scene.

**13 of 20 comparable in band** (13 in 225). Out of band: `goals` 4,97
against 2,68 ± 1,65, `shots` 30,70 against 24,60 ± 5,46, `passes` 1188,43 against
887,68 ± 122,81, `passes_accurate` 1077,40 against 739,17 ± 124,79,
`aerial_duels` 8,87 against 38,14 ± 12,98, `throw_ins` 20,53 against 42,72 ± 8,92
and `offsides` 6,73 against 4,26 ± 2,40 (6,95 in 225: out by 0,07 from the
upper limit). The six old rows stay with archived causes: pass
volume (DD-82), sideline exit not attributed by the source (DD-94), aerial
duel (OI-100), shot on target (RUN 98). The seventh was investigated in RUN 101:
the whistle has no geometry bug and 73% of cases arise from the defensive line
dropping back after the attacker's last decision; the 50 cm stay unchanged.
`ground_duels` 155,77 is just inside the lower limit (155,09): it is watched,
not tuned. No number was adjusted to fall back into band.

| metric | 226 | 225 | real | note |
|---|---|---|---|---|
| goals | 4.97 | 5.47 | 2.68 ± 1.65 | out, RUN 98 |
| own_goals | 0.33 | 0.23 | 0.10 ± 0.31 | in band |
| shots | 30.70 | 31.90 | 24.60 ± 5.46 | out by 0,64, not tuned |
| shots_on_target | 10.87 | 10.90 | 8.69 ± 3.22 | in band |
| penalties | 0.17 | 0.18 | 0.33 ± 0.56 | in band |
| passes | 1188.43 | 1182.80 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1077.40 | 1067.63 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 7.97 | 9.55 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 8.87 | 8.40 | 38.14 ± 12.98 | out, OI-100 |
| ground_duels | 155.77 | 160.78 | 182.63 ± 27.54 | in band, 0,68 from lower limit |
| take_ons_won | 18.25 | 19.52 | 16.03 ± 5.67 | in band |
| fouls | 21.77 | 21.70 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.83 | 2.52 | 3.97 ± 1.96 | in band |
| red_cards | 0.17 | 0.33 | 0.24 ± 0.49 | in band |
| corners | 8.60 | 8.52 | 10.30 ± 3.58 | in band |
| throw_ins | 20.53 | 21.05 | 42.72 ± 8.92 | out, DD-94 |
| goal_kicks | 17.62 | 18.05 | 17.15 ± 4.20 | in band |
| free_kicks | 27.30 | 27.37 | 29.45 ± 6.81 | in band |
| offsides | 6.73 | 6.95 | 4.26 ± 2.40 | out by 0,07, investigated RUN 101: not a bug |
| clearances | 26.02 | 25.42 | 29.53 ± 8.65 | in band |
| interceptions | 72.90 | 72.37 | 89.86 ± 13.97 | not comparable |
| saves | 6.53 | 6.15 | 6.70 ± 2.82 | in band |
| stoppage_first_half_min | 2.95 | 3.45 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.55 | 5.64 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Golden L0 and L1 regenerated, seeds moved: cup and shootout-only 55 → 58,
level at 90' 55 → 45, offside header 42 unchanged. The cup golden is
`58:2e8d8dd470fe1cac8b4563f1f525bfbc94f0885bb928c052bb5fb916fd71d36b`.
Goals, shots and offsides move slightly toward the band without tuning: they remain
clues, not numbers to recalibrate. The remaining part of T17 (first act of the
other restarts, indirect free kick) was not touched.

## The measurement of 227 (2026-11-28, opencode, DD-100/ADR-120)

Same command and bands as 226. T22: the red card says
`second_yellow`, true only if Law 12 turned a second
booking into a red; the yellow stays as before and season discipline keeps
inferring it. No new number, threshold, option or event (A5-bis).

**13 of 20 comparable in band**, the same as 226: out remain `goals`
4,97, `shots` 30,70, `passes` 1188,43, `passes_accurate` 1077,40,
`aerial_duels` 8,87, `throw_ins` 20,53 and `offsides` 6,73, all with their cause
already archived (DD-82/91, DD-92, OI-100/DD-93, DD-94 and RUN 101). No
row was moved toward the band by changing a value.

The state hash includes events: the new field changes the base and instructed L0
goldens, which were regenerated. The cup has no reds and stays identical;
identical too remain the golden L1, the seeds and the cup seed (58).

## The measurement of 228 (2026-11-28, DD-101/ADR-121)

Same command and bands as 227. T22/S8: at the keeper's sending-off during play
the gloves pass immediately to the mate closest to his own goal, and every
in-play reader reads `spatial.goalkeeper` instead of the first squad entry.
No new number, gate, event or gesture (A5-bis).

**13 of 20 comparable in band**, row by row the same as 227.
None of the 60 seeds has a sent-off keeper: `goals` 4,97, `shots` 30,70,
`passes` 1188,43, `passes_accurate` 1077,40, `aerial_duels` 8,87,
`throw_ins` 20,53 and `offsides` 6,73 stay out with causes already
archived (DD-82/91, DD-92, OI-100/DD-93, DD-94 and RUN 101). No row
was moved toward the band by changing a value.

No hash changes: the seeds of the L0 goldens, the cup and the golden L1
stay identical; only the comments citing `SIM_VERSION` 228 were updated.
The guard `the_gloves_pass_at_the_send_off_not_at_the_stoppage` and
`laws_hold.rs` cover the gloves passing in the same tick as the
card, not at the following stoppage.

## The measurement of 236 (2026-11-28, DD-112)

Same command and bands as 235. Three state readers aligned with already
decided rules: possession after a back pass taken with the hands stays with
whoever takes the free kick; the keeper read at first touch is the one with
the gloves; offside marks are cleared on an opponent's clearance.
No new number or option (A5-bis).

**12 of 20 comparable in band**, as in 235. Goals 5,55, shots 34,20,
`shots_on_target` 14,02, passes 1181,43, offsides 7,27: they move with
the new state readings, without tuning. The eight out-of-band rows
keep their already archived cause. Golden L0/L1 and seeds regenerated (cup
42 → 76, 90′ draw 42 → 43, decisive 43 → 42, shootout 76, header 42).

## The measurement of 235 (2026-11-28, DD-110)

Same command and bands as 234. The opponent's distance in an aerial contest
is now measured at the same point as one's own target: drop point for
the high ball, the ball itself on the ground. Before, the two numbers were at
different points and the second man did not set off. No new number, radius or gate
(A5-bis).

**12 of 20 comparable in band**, row by row identical to 234: goals
5,75, shots 33,78, `shots_on_target` 13,72, passes 1178,47, offsides
6,95, aerial duels 9,47. No seed in the window has a contest in which
the distance to the drop point changes the choice: the fix is a reading fix and its
effect must be sought with an end-to-end twin (DD-111 open), not in the
average of the 60 matches. Golden and seeds unchanged.

## The measurement of 247 (2026-11-29, headed-clearance bug)

SIM 246 had given the headed clearance the foot-clearance gates: beyond 25 m from his own goal the `Clear` option did not exist and `Actor::first_time` returned `None`, so the engine forced control. It was a **reading bug**, not a player choice (probe verdict: 92 decisions beyond 25 m, 0 `Clear` candidates, 0 clearances). SIM 247 makes `high_ball` travel in the perceived scene and skips the two gates only for the air: the headed clearance goes back from 1,57 to 3,68/match on seeds 42..101, the total from 14,22 to 16,62. The residue against the automatic branch's 7,02 are controls really chosen by the player, not missing numbers (A5-bis).

**380 seeds (one real season), two-source bundle: 12 of 20 covered**, as in 246 but with `clearances` 17,13 against 15,20. Out: `passes` and `ground_duels` (cop=1/2), `passes_accurate`, `aerial_duels`, `take_ons_won`, `corners`, `throw_ins`, `clearances` (cop=0/2). With the DD-122 envelope (60 seeds, 9 tactics) we are at **16 of 20 covered**: `passes`, `passes_accurate`, `take_ons_won`, `corners` and `goal_kicks` are covered too, because the tendencies' interval meets the real union — a style cause, not an ability one; the Mid/Normal value stays printed alongside. Still uncovered: `aerial_duels` (4,33–9,85 against 25,16–78,50: it is not only definition, it must be investigated as a bug), `ground_duels`, `throw_ins` and `clearances` (envelope 13,92–25,50 intersects the union 20,88–61,58 but with only one supporting source: DD-121 asks for two). No number was chosen to cover these rows. Golden L0 and seeds regenerated (cup 67, level 43, kicks 67, header 44, decisive 42).

## The measurement of 248

Three reading/physics bugs of DD-120 were fixed with twins: `arrival` now reads the opponent from the perceived scene (`an_unseen_man_does_not_press_the_arrival`), the high ball is imaged at the contact point instead of the end of the tick (`the_first_touch_is_imaged_at_the_contact_not_at_the_end_of_the_tick`), and the landing chosen by `Actor::first_time` now directs the header (`the_header_goes_to_the_landing_he_chose`). No number, option or gate was added (A5-bis). `aerial_duels` was investigated as a bug first: the chain `Duel{aerial:true}` is complete and the gap is a source unit (Wyscout halves per-player rows, openplay does not; about 80% of high balls have no contender in real matches too), so the row is left uncovered with its cause declared. **Measured on 42..101 (60 seeds) against the flattened two-source bundle, in two columns (DD-123): 16 of 20 comparable covered with the DD-122 envelope, 13 of 20 with Mid/Normal alone (`cop=2/2`).** The envelope count is the same as 247 (16 of 20); the Mid/Normal count is on 60 seeds, so it is not comparable with the 12 of 20 that 247 measured on 380 seeds; the 380-seed season measure at 248 is order 1 of the operator's loop. Mid/Normal against the union: goals 3,63 (2,68 ± 1,65), shots 28,80, on target 11,15, passes 1087,00 (944,12 ± 179,25, cop 1/2), accurate 987,65 (cop 0/2), take_ons_won 24,75 (cop 0/2), corners 6,92, throw_ins 20,47 (42,75 ± 8,95), goal_kicks 13,98, offsides 5,83, clearances 16,88 (41,23 ± 20,35), saves 5,70. Covered only with the envelope (style clues, not closed rows): `passes`, `passes_accurate`, `take_ons_won`. Uncovered: `aerial_duels` 5,32 (envelope 4,22-10,43 against 25,16-78,50; declared as a source unit above), `ground_duels` 186,23 (cop 1/2; openplay's row is a tackle proxy), `throw_ins` 20,47 (envelope 14,38-27,40) and `clearances` 16,88 (envelope 14,05-25,12 meets the union with a single supporting source). No number was chosen to cover these rows (A5-bis). Trap met in this measure: `compare` reads the bundle only once flattened by `ds-reference bundle`; with the bare manifest the real side is empty. Golden L0 and seeds regenerated (cup 43, level 43, kicks 43, header 46, decided 42).

## The measurement of 245 (2026-11-29, closure DD-109/DD-119)

Same command and bands as 244. DD-109 grades the shot's `clear` instead of zeroing it when the only contender has infinite margin: the guard changes, the 42..101 measurement does not move (**14 of 20 comparable in band**, identical to 244) and golden and seeds stay unchanged — no seed in the window falls in the case covered by the guard. DD-119 closed without model change: the block already reads 4730 cm with ball against 3700 without and shift 270, with a mirror guard.

`clearances` 20,22 against 29,53 ± 8,65 (out by 0,66): the count is exact (`engine.rs:136`, one event per act; the Wyscout side reproduces 29,531579 on the raw, `eventId 7 / subEventId 71`). It is not the goal-kick gap: every clearance goes through `technique.rs:504-510` (foot) or `:396-402` (head). The difference is of **repertoire and definition**: the foot is offered only within `clear_zone_cm` and under pressure (`read.rs:1340`) and the head remains an automatic rule although ADR-064 step 4 wants it as a choice (`doctrine/adr/064:33`). On the raw Wyscout 58,30% of clearances carry tag `1401` (interception) against the engine's 8,41%, and there is 1 kick-off per match labeled `Clearance`: the report uses a wider observer label. StatsBomb Liga 2020/21 (ADR-064:14) gives 16,2 foot and 13,8 head against the engine's 13,20 + 7,02; different competition and license, only a clue. No value chosen by looking at the band (A5-bis); DD-120 open to complete ADR-064 step 4, not to tune.

## The measurement of 244 (2026-11-29, seventh audit/fix loop)

Same command and bands as 243. Two goal-line-exit branches applied the restart without telling it: `GoalKick` entered the count only when the whistle passed through `restart_if_out`. Now `tell_restart` is the only point translating a restart into an event, wherever it is assigned. The imagined receiver uses his own believed nerves (SIM 241 had corrected only the foot). The narrative chooses the scorer's shot. T14-bis: the 90′ whistle is emitted even when extra time follows, so second-half stoppage is read from the right boundary. No new number or option (A5-bis).

**14 of 20 comparable in band** (was 13). `goal_kicks` 14,00 returns to band 12,95–21,35 for one more told event, not for tuning. With DD-118 `take_ons_won` drops from 26,50 to **25,43**: removing shielding from the count is not enough to return to band 10,36–21,70, so the residue remains a TakeOn choice-frequency cause, declared and not tuned. Still out: passes, accurate passes, aerial duels (definition per contender), `take_ons_won`, throw-ins, clearances. Golden L0 and seeds regenerated (cup/shootout 99→50, level 43→50, header 42→51, decisive unchanged 42).

## The measurement of 243 (2026-11-29, sixth audit/fix loop)

Same command and bands as 242. The defender entering the duel is the nearest to the ball, the jockey uses the pressure band because it makes no contact (ADR-042), the tool does not count shootout kicks as match events (Law 10), the package is validated per league and `RunReport::is_ok` rejects an empty run. No new number or option (A5-bis).

**13 of 20 comparable in band**, as in 242. `goal_kicks` 12,17 stays out by 0,78 from the lower limit; `take_ons_won` 25,18 out with the choice cause already declared. The candidate DD on the TakeOn `past` gain was examined and **discarded**: `sure` is the probability of winning the contact, not a declaration of having already beaten the man. Golden L0 regenerated, seeds unchanged.

## The measurement of 242 (2026-11-29, fifth audit/fix loop)

Same command and bands as 241. The loft weighs the error with its own target's distance, the header reads the perceived scene, the indirect kick attributes the shot to the taker read before `pending` was cleared, the `--check` gate rejects empty scenarios and the team card reads the most recent `bodies` fact. No new number or option (A5-bis).

**13 of 20 comparable in band**, as in 241. `goal_kicks` 12,48 is out by 0,47 from the lower limit; `take_ons_won` 25,32 stays out with the choice cause already declared. No row was touched to fall back in. Golden L0 and seeds regenerated (cup/shootout 67 → 99, level 42 → 43, decisive 43 → 42, header unchanged 42).

## The measurement of 241 (2026-11-29, fourth audit/fix loop)

Same command and bands as 240. The imagined receiver in the lookahead kicks with the believed mate's foot, the interception of a first-time clearance stays counted, the take-on won under jockey brings its ground duel, and "Why" says the record's minute. No new number or option (A5-bis).

**13 of 20 comparable in band**, as in 240. `take_ons_won` 25,90 stays out: the count is clean (a Dribble without Duel is no longer counted and the engine now emits the Duel), so the excess is TakeOn choice frequency and must be decided with a DD, not a weight. Golden L0 and seeds regenerated (cup/shootout 59 → 67, level 50 → 42, decisive at 90′ 42 → 43, header unchanged 42).

## The measurement of 240 (2026-11-29, third audit/fix loop)

Same command and bands as 239. The throw-in is read with the hands and without kicking pressure (Law 15), the first touch reads the opponent from the perceived scene (ADR-062), the 2.5D dive follows gaze (view only). No new number or option (A5-bis).

**13 of 20 comparable in band** (12 in 239): `offsides` 6,58 returns (upper limit 6,66); `shots_on_target` 10,10 stays in band. The eight known rows stay out, first of all `take_ons_won` 27,20: a probe on 60 seeds (1557 Dribbles, 0 without a `won` field, 0 duplicates, 95,9% from the tackle branch) rules out double counting and the post-hoc label; the cause is won-TakeOn behavior and must be decided with a DD, not tuned. Golden L0 and seeds regenerated (cup/shootout 52 → 59, level unchanged 50, header 52 → 42).

## The measurement of 239 (2026-11-29, finding without DD)

Same command and bands as 238. SIM 239 gathers the remaining code findings of the second audit: at the whistle a knock and a plan on the same man count as one Law 3 substitution only, and the already substituted entrant does not come back on; at first touch the scene receives `heights` and `intesa` as for the carrier. No new number or option (A5-bis).

**12 of 20 comparable in band**, as in 238. `shots` 28,13, `shots_on_target` 9,63, `take_ons_won` 25,55: the latter stays out with the cause to investigate, not to tune. Only the instructed golden changes; the seeds and the base L0 golden stay identical. `SEASON_VERSION` 11 for the L1 findings on fixed role and match seed, with no effect on the measurement.

## The measurement of 238 (2026-11-29, DD-116/117)

Same command and bands as 237. The carrier imagines his own run with his own step (DD-116) and the second defender reads the challenge as an act of the second man, graded by the danger the first leaves and without inheriting the first reader's tick (DD-117). No number or option chosen by looking at the band (A5-bis).

**12 of 20 comparable in band** (11 in 237): `shots` 28,10 and `shots_on_target` 9,63 return, having left by a few centimeters in 237; `take_ons_won` 25,48 leaves against 16,03 ± 5,67. `corners` 6,73 returns by one centimeter from the lower limit. The eight out rows keep their declared cause: no tuning took place. Golden L0/L1 and seeds regenerated (cup and shootout 74 → 52, level at 90′ 44 → 50, offside header 42 → 52).

## The measurement of 237 (2026-11-28, DD-113/114/115)

Same command and bands as 234. SIM 237 gathers the findings of `audit_bug_repo.md`: recognition tied to the perceived man (DD-113), identity role separate from the tactical place (DD-114, `SEASON_VERSION` 10), proneness removed from `role_fit` (DD-115), a single pressure for the kick, the indirect into his own goal, `ShotType` from the chosen aim, gloves read for identity, record v3 and pack validation. No number or option chosen by looking at the band (A5-bis).

**11 of 20 comparable in band** (12 in 234): `shots` 30,22 against 24,60 ± 5,46 (0,16 above the limit), `shots_on_target` 11,97 against 8,69 ± 3,22 (0,06 above) leave, `goal_kicks` 11,47 against 17,15 ± 4,20 and `clearances` 18,47 against 29,53 ± 8,65; `free_kicks` 30,73 returns. The other rows keep their declared cause. The two shot rows are a few centimeters from the limit and were not touched: the measurement must be reread with SIM 238 (wall on the goal line, Law 13) before any decision. Golden L0/L1 and seeds regenerated (cup and shootout 76 → 74, level at 90′ 43 → 44).

## The measurement of 234 (2026-11-28, DD-108)

Same command and bands as 233. The forecast of shot blocks now reads
the individual candidate's power instead of only the strong shot; the explosive
strength stays the declared average because the shooter's body is not a
plan-B fact (DD-109 open). No new number or option (A5-bis).

**12 of 20 comparable in band**, as in 233. Goals 5,75, shots 33,78,
`shots_on_target` 13,72, passes 1178,47, offsides 6,95: they move with
the new shot reading, without any value chosen by looking at the band.
The eight out-of-band rows keep their already archived cause. Golden L0/L1 and
seeds regenerated (cup and level 50 → 42, decisive friendly 42 → 43,
shootout 42, header 42). The shot's `clear` remains a binary veto:
DD-109 open, no engine change.

## The measurement of 233 (2026-11-28, DD-106)

Same command and bands as 232. The loft and the clearance were evaluated with
an average footballer's error (`error_rad(0.5, 0.75, …)`), while the engine
kicks them with the player's technique (`resolve_pass`, `resolve_clearance`).
Now both use `own_pass_spread`, the same reading as the ground pass:
the error the player expects from his own foot, his
composure and the declared scale of the passing error; the clearance is
read at full power, as the engine executes it. No new number or option
(A5-bis).

**12 of 20 comparable in band**, as in 232. Goals 5,58, shots 32,80,
`shots_on_target` 13,18, passes 1172,00, offsides 6,77: they move
according to the new long-kick reading, without any value looked for in
the band. The eight out-of-band rows keep the already archived cause
(DD-82/91, DD-92, RUN 103, OI-100/DD-93, DD-94, DD?-88). Golden L0/L1 and
seeds regenerated (cup and level 43 → 50, shootout 50, header unchanged 42).

## The measurement of 232 (2026-11-28, DD-105)

Same command and bands as 231. Two readers of kicking pressure —
`decide` (the one the passer expects) and `play_shot` (the one the
shot meets) — still excluded `opponents.iter().skip(1)` believing it
was the keeper: after SIM 228 that place can be a moving man who
presses, and the one really wearing the gloves was being counted. Now both read
`spatial.goalkeeper(...)` through a single helper, the same truth SIM
230 had already given the clearance. No new number, radius or option
(A5-bis).

**12 of 20 comparable in band**, row by row identical to 231: goals
4,98, shots 32,13, `shots_on_target` 12,32, passes 1178,52, offsides
7,12. No seed in the window has a keeper changing during play, so
the fix does not touch the 60 measured matches; the eight out-of-band rows
keep the already archived cause. Golden and seeds unchanged, only
version comments updated.

## The measurement of 231 (2026-11-28, DD-104/ADR-124)

Same command and bands as 230. Residue T17: on a dead ball the taker
still had the live-ball carrier's options. Read-only probe on seeds
42..101: 1291 first non-kick actions, kick-off carried in 60 matches out
of 60. `dead_ball` enters the scene and removes carrying, waiting and `Shift`;
passes, shots and clearances remain. With no options the fallback is the long kick
with `clear_length_cm` already declared in `kick.json`: no new number or event
(A5-bis).

**12 of 20 comparable in band** (was 13): goals 4,98, shots 32,13,
`shots_on_target` 12,32, passes 1178,52, offsides 7,12. Eight rows out of
band: the seven already archived and `offsides`, which moves 0,46 past the
upper limit (+0,47) as a consequence of the new kick-offs taken with a kick
instead of carrying; it is a declared effect of the rule, not a value looked for
in the band. `shots_on_target` stays out with RUN 103's cause
(exact count, extra from the 229 indirect kicks), not tuned. Golden
L0 base/instructed/cup and L1 regenerated: cup seeds 131 → 43, 90′ draw
50 → 43, first shootout kick 43, header 44 → 42.

## The measurement of 230 (2026-11-28, DD-103/ADR-123)

Same command and bands as 229. Last T22 residue: the clearance's pressure
excluded the first squad man, who after gloves passing in play (SIM 228) is no
longer the keeper. Now it excludes `spatial.goalkeeper`, the man holding
the gloves at that moment (Law 3). `denial` and wall were already
closed by ADR-121. No new number, radius, threshold, option or event
(A5-bis).

**13 of 20 comparable in band**, row by row identical to 229: goals 5,07,
shots 33,95, `shots_on_target` 13,40, passes 1184,18, offsides 6,65. The
seven out-of-band rows keep their already archived cause; `shots_on_target`
is investigated in RUN 103: exact count, the extra arises from 229's indirect
kicks, not tuned. No golden or cup seed has a keeper changing during
play: hash and seeds unchanged, only version comments updated. With this T22 is
closed.

## The measurement of 229 (2026-11-28, DD-102/ADR-122)

Same command and bands as 228. T22 with the T17 residue: a mate's deliberate
pass taken with the hands by the keeper now gives an indirect free kick
from the point of contact (from the six-yard line if the contact
was inside), and the first kick's goal does not count until another man
touches the ball. No new number, threshold, option, card or event
(A5-bis).

**13 of 20 comparable in band**, as in 228. `offsides` 6,65 against
4,26 ± 2,40 returns by one centimeter (it was 6,73 out); `shots_on_target`
13,40 against 8,69 ± 3,22 leaves (it was in band), together with `goals` 5,07,
`shots` 33,95, `passes` 1184,18, `passes_accurate` 1075,05, `aerial_duels`
8,55 and `throw_ins` 20,73. The last six keep their already archived cause
(DD-82/91, DD-92, OI-100/DD-93, DD-94); `shots_on_target` follows shot
volume and is investigated in RUN 103: exact count, cause in the new
indirect kicks, not tuned. No value was chosen by looking at the band.

Behavior changes, so all hashes were regenerated: golden
L0 base and instructed, golden L0 cup with seed 58 → 131, test seeds (offside
header 42 → 44, 90′ draw 45 → 50) and golden L1. No tuning.

## RUN 101 — the offside whistle read on the pass (2026-11-28, read-only)

Open question since 225: `offsides` 6,73 against 4,26 ± 2,40 — whistle bug or
declared difference? Temporary probe on `tools/ds-reference/examples/` (later
removed): for every `FreeKick` with `reason: offside` of seeds 42..101, it reconstructs
from the tick record the **true** second-opponent line at `played_tick`, the
author's place and the same line three seconds earlier. No number, threshold or
gesture of the model was touched (A5-bis).

**The whistle has no geometry bug: 404 out of 404** (6,73 ± 2,36 per match) have
the author beyond the second opponent's line when the ball was
played; none was flagged offside while level. The engine's deviation,
2,36, is almost the report's 2,40: the mean is 1,03 SD above
the real one, just outside the band.

The premise written in 226 was wrong and is corrected here: the whistle **does not**
read perceived positions. `mark_offside_at_pass` (`referee.rs:499-505`) uses
`self.spatial.agent`, i.e. the true bodies; `offside_to` (`read.rs:182`) serves only
the passer's reading, who may believe a mate onside whom the referee
sees beyond the line (ADR-062 (b)). The two readings are not the same act.

**Cause of the flags:** 361 of 404 saw the line drop back toward their
own goal in the preceding three seconds; in 295 (73% of the total) the author was
still level three seconds earlier and it is the line that passed him, while in 109 he was
already beyond. Distance beyond the line at the pass: 130 within 50 cm, 105 between 51 and
150, 100 between 151 and 400, 69 beyond 400. The 50 cm margin used for the forwards'
place (ADR-118) has nothing to do with the whistle and must not be changed by looking at
the count.

**Conclusion:** it is neither a bug to fix nor a tuning to perform. The row
stays out by 0,07 with the declared cause: the defensive line drops back
in the interval between two attacker decisions, in an engine that plays more
passes than the report (DD-82). No engine change, no new `SIM_VERSION`.

## RUN 102 — the yellow for "promising action" has no definition (2026-11-28, read-only)

T16 asks for the missing yellow; the naive reading (every foul without advantage
in the other half, by a man not already booked) was tried on a temporary probe
on seeds 42..101, without touching the engine. Result: 21,77 fouls, 1,03 with
advantage, 10,32 in the other half — and **8,08 new bookings per match** against
the 2,83 already issued and the real 3,97 ± 1,96. Among the candidates, 7,62 are tackles
from behind and 7,82 slides: the engine leaves them without a card only because
the approach is below `reckless`'s threshold in `laws.json`, not because a player
choice is missing.

With LUNA the finger is the foul and the act that stops; the moon is the defender
who chose how to come in and the referee who reads the opportunity. Carding the
other half's area would introduce a number taken from geometry, not a rule:
A5-bis forbids using the yellows' band to choose it, and the `fouls`,
`yellow_cards` and `red_cards` rows are already in band. T16 stays open awaiting a
sourceable definition of "promising action" (sources: Law 12 and the raw Wyscout
card data), not a threshold. Probe removed, no new `SIM_VERSION`.

## RUN 103 — `shots_on_target`: exact count, cause in the back pass (2026-11-28, read-only)

Open question since 229: `shots_on_target` 13,40 against 8,69 ± 3,22 — counting bug or
shot volume? Temporary probe on `tools/ds-reference/examples/`
(later removed), seeds 42..101, no engine file touched.

**The count is not at fault.** The `engine.rs::count` chain closes
exactly: 2.037 shots (33,95/m), 1.147 with `on_target` true (19,12/m, 56,3%
— target geometry, SIM 203, RUN 98), 343 blocked shots on target
(5,72/m) subtracted as Wyscout and StatsBomb do, 1.147 − 343 = 804 = **13,40/m**,
the metric. No double counting and no event changed: the flag stays
geometric and reads the kick's arrival point, not the outcome.

**The jump arises from 229's Law 12.** 230 indirect free kicks for a back pass
taken with the hands, 3,83/m; 211 shots (3,52/m) within 12 events of
the whistle, 196 of which are the opponent's first kick, 181 of the 211 on
target (3,02/m). Before 229 the same scene was a `Save` with `claim: true`
without a whistle and without a restart: those shots did not exist. 228 was 10,33 in
band; 229 adds them and the row leaves.

**Open clue, not tuning:** 3,83 back passes taken with the hands per match
is a high number for real football, where a deliberate pass to the keeper is
rare; the raw Wyscout has no tag for the offense and gives no band. With
LUNA the finger is the mates' pass and the keeper's hands, the moon is the
same keeper who chooses to take it: the rule does not impose the foot on him
(ADR-122), but a source of its own is needed to say how often he chooses it. A5-bis
forbids adjusting the choice by looking at the band; the row stays out with the
declared cause, no new `SIM_VERSION`.

## The measurement of 225 (2026-11-27, opencode, DD-98/ADR-118)

Same command and bands as 224. T23: with the ball the forwards wait on the
penultimate opponent's line, short by the same `onside_margin_cm` already used
by ADR-070's run, even without a task on the board. No gate on the
pass, no new margin, weight or gesture, no number chosen by looking at
the band (A5-bis). The twin `the_forward_waits_on_the_line_without_an_order`
changes only the role in the same scene.

**13 of 20 comparable in band** (14 in 224). Out of band: `goals` 5,47
against 2,68 ± 1,65, `shots` 31,90 against 24,60 ± 5,46, `passes` 1182,80 against
887,68 ± 122,81, `passes_accurate` 1067,63 against 739,17 ± 124,79,
`aerial_duels` 8,40 against 38,14 ± 12,98, `throw_ins` 21,05 against 42,72 ± 8,92
and `offsides` 6,95 against 4,26 ± 2,40 (6,15 in 224: out by 0,29 from the
upper limit). The six old rows stay with archived causes: pass
volume (DD-82), sideline exit not attributed by the source (DD-94), aerial
duel (OI-100), shot on target (RUN 98). The seventh is new and must be investigated as a
possible bug, not tuned: the forward's place reads `second_last` from true
positions, the whistle reads `offside_to` from perceived positions with the
eye threshold (ADR-062 (b)); the 50 cm margin is not a written sight threshold
and must not be changed by looking at the count (A5-bis).

| metric | 225 | 224 | real | note |
|---|---|---|---|---|
| goals | 5.47 | 5.13 | 2.68 ± 1.65 | out, RUN 98 |
| own_goals | 0.23 | 0.28 | 0.10 ± 0.31 | in band |
| shots | 31.90 | 31.02 | 24.60 ± 5.46 | out by 1,84, not tuned |
| shots_on_target | 10.90 | 10.33 | 8.69 ± 3.22 | in band |
| penalties | 0.18 | 0.25 | 0.33 ± 0.56 | in band |
| passes | 1182.80 | 1191.65 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1067.63 | 1080.05 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 9.55 | 8.63 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 8.40 | 8.55 | 38.14 ± 12.98 | out, OI-100 |
| ground_duels | 160.78 | 161.18 | 182.63 ± 27.54 | in band |
| take_ons_won | 19.52 | 20.00 | 16.03 ± 5.67 | in band |
| fouls | 21.70 | 22.17 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.52 | 2.68 | 3.97 ± 1.96 | in band |
| red_cards | 0.33 | 0.22 | 0.24 ± 0.49 | in band |
| corners | 8.52 | 8.30 | 10.30 ± 3.58 | in band |
| throw_ins | 21.05 | 20.22 | 42.72 ± 8.92 | out, DD-94 |
| goal_kicks | 18.05 | 16.13 | 17.15 ± 4.20 | in band |
| free_kicks | 27.37 | 26.68 | 29.45 ± 6.81 | in band |
| offsides | 6.95 | 6.15 | 4.26 ± 2.40 | out by 0,29, to investigate |
| clearances | 25.42 | 26.42 | 29.53 ± 8.65 | in band |
| interceptions | 72.37 | 70.10 | 89.86 ± 13.97 | not comparable |
| saves | 6.15 | 5.87 | 6.70 ± 2.82 | in band |
| stoppage_first_half_min | 3.45 | 2.98 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.64 | 5.76 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Golden L0 and L1 regenerated, seeds moved: cup and shootout-only 115 → 55,
level at 90' 44 → 55, offside header 45 → 42. The cup golden is
`55:68dff084d68b080c174315186aff2ae676179e462659ace9e975a5b12549fc86`. Goals and
shots rise together with the forwards now staying onside: they are clues of a
downstream cause, not numbers to recalibrate.

## RUN 100 — a 360 sample: what it says and what it does not (2026-11-27, read-only)

Outside the repository, from `statsbomb/open-data/data/three-sixty/3773377.json`
(La Liga 2020/21, Barcelona–Valencia, the match with the most shots of RUN 97's 35):
3.512 frames, all with a UUID present in the 3.717 events already downloaded.
No tracked engine file touched.

At the shot: 35/35 frames, 34 with a single keeper named, 25 with endpoint z
height, 24 with both. Keeper → endpoint x–y distance (StatsBomb 120×80 yard
coordinates): median 1,79 yard in the 8 `Saved`, 4,27 in the 4 `Goal`,
6,45 in the 12 `Off T`, 16,07 in the 9 `Blocked`. With LUNA the finger is the
keeper's position in the event frame and the moon is the same man who read the
flight and chose HOW to save: the frame records where he was, not the choice,
the body's height or the instant of crossing. The source therefore gives a true
geometry at the shot, but not reach in the air: it does not close DD-92 and does not
authorize tuning `save.json` (A5-bis). A single sample, 4 goals: no new band.

At aerial duels: 19 `Duel` events of type `Aerial` in the match, 18 with frames.
Duel frames have coordinates rotated by 180° relative to `location`
(`(x, y) → (120−x, 80−y)`); aligned on the actor, all 18 have at least 2
players within 2 yards of the duel point (median 2, max 3). With LUNA the
finger is the bodies present and the event label, the moon is whoever chooses
HOW to contest: the frame confirms the already labeled duel pair, not how many
high flights become duels. The cause of volume (38,14 real against the engine's
8,10) remains as in RUN 96: DD-93 stays closed, no new radius or
window.

Outcome: no bump, golden, seed, parameter or test touched. 15 of 20
comparable in band, unchanged; `goals` and `aerial_duels` stay out of band with
their archived causes.

## The measurement of 221 (2026-11-27, opencode)

Same command and bands as 220. One bump only: DD-86 removes the veto
on the imagined outcome of the contested loft. 39,26% of real duels with a
high pass/cross in the preceding 5 s are won by whoever kicked it: the
passer chooses the loft even when losing the air, so `sure = 0` was a
clamp on the HOW, not perception (ADR-062) nor a rule. SIM 221 grades with
imagined aerial strength only the branch the veto zeroed; the already won
branch stays bit-identical to 220. A first version that also graded the won
branch brought `aerial_duels` to 3,48 and weakened the strong-case guard:
corrected as a bug, not recalibrated by looking at the table (A5-bis).

**11 of 20 comparable in band**, as at 220; no row enters or leaves
the band. `aerial_duels` 4,75 against 38,14 ± 12,98 stays out: the veto
was false, but it was not the tank of the ~33 missing duels (RUN 79:
current perception can recover +0,62/match; 40,0% of real duels
follow a restart, a separate cause). `goals` 4,73 is out by 0,40 from the
upper band (it was 4,33, out by 0,008): the change of passing choices propagates,
as already happened at 219; it is not tuned to bring it back in.

| metric | 221 | 220 | real | note |
|---|---|---|---|---|
| goals | 4.73 | 4.33 | 2.68 ± 1.65 | out by 0,40, not tuned |
| own_goals | 0.27 | 0.20 | 0.10 ± 0.31 | in band |
| shots | 27.27 | 26.55 | 24.60 ± 5.46 | in band |
| shots_on_target | 8.55 | 8.17 | 8.69 ± 3.22 | in band |
| penalties | 0.20 | 0.13 | 0.33 ± 0.56 | in band |
| passes | 1143.52 | 1137.20 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1064.23 | 1056.60 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 6.90 | 7.45 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 4.75 | 4.87 | 38.14 ± 12.98 | out, DD-86: false veto, not the volume |
| ground_duels | 156.70 | 158.58 | 182.63 ± 27.54 | in band |
| take_ons_won | 18.55 | 18.80 | 16.03 ± 5.67 | in band |
| fouls | 21.05 | 21.42 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.28 | 2.15 | 3.97 ± 1.96 | in band |
| red_cards | 0.22 | 0.28 | 0.24 ± 0.49 | in band |
| corners | 8.85 | 9.17 | 10.30 ± 3.58 | in band |
| throw_ins | 21.40 | 22.57 | 42.72 ± 8.92 | out, OI-100 (RUN 76) |
| goal_kicks | 10.85 | 10.35 | 17.15 ± 4.20 | out, DD-85 without change |
| free_kicks | 21.32 | 21.77 | 29.45 ± 6.81 | out by 1,32 |
| offsides | 1.52 | 1.60 | 4.26 ± 2.40 | out, DD?-88 |
| clearances | 19.82 | 20.13 | 29.53 ± 8.65 | out, DD?-89 |
| interceptions | 49.13 | 49.75 | 89.86 ± 13.97 | not comparable |
| saves | 4.35 | 4.27 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 2.57 | 2.48 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.60 | 5.27 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Golden L0 base/instructed/cup regenerated (cup seed 166 -> 62); golden L1
`3e8babad…`. Fixtures moved from the new-play: offside header 50 ->
79, level at 90' 44 -> 53, knock 43 -> 42, shootout-only 166 -> 62. The
movement guard now excludes the body sent to the bench after a red.

## The measurement of 220 (2026-11-26, opencode)

Same command and bands as 219. One bump only: DD-84 amends DD-71. The source
says `take_ons_won` is the ground attacking duel won with the take-on tag
(`eventId 1`, `subEventId 11`, tags 503/504 + 703), not physically beating
the man: on the local raw those duels are 16,03/match, exactly
the report average, while defensive duels won with the same tag
(6,97/match) are not counted by the source. The engine told the
`Dribble` label only after beating the man, with a goal comparison that was
neither perception nor a rule of the game; now it tells it at the won contact,
common to the challenge and jockey branches. No number chosen by looking at
the table (A5-bis). **11 of 20 comparable** (was 10): only
`take_ons_won` enters the band, everything else is unchanged.

| metric | 220 | 219 | real | note |
|---|---|---|---|---|
| goals | 4.33 | 4.33 | 2.68 ± 1.65 | out by 0,008, not tuned |
| own_goals | 0.20 | 0.20 | 0.10 ± 0.31 | in band |
| shots | 26.55 | 26.55 | 24.60 ± 5.46 | in band |
| shots_on_target | 8.17 | 8.17 | 8.69 ± 3.22 | in band |
| penalties | 0.13 | 0.13 | 0.33 ± 0.56 | in band |
| passes | 1137.20 | 1137.20 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1056.60 | 1056.60 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 7.45 | 7.45 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 4.87 | 4.87 | 38.14 ± 12.98 | out, DD?-86 |
| ground_duels | 158.58 | 158.58 | 182.63 ± 27.54 | in band |
| take_ons_won | 18.80 | 7.98 | 16.03 ± 5.67 | in band, DD-84 closes the definition |
| fouls | 21.42 | 21.42 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.15 | 2.15 | 3.97 ± 1.96 | in band |
| red_cards | 0.28 | 0.28 | 0.24 ± 0.49 | in band |
| corners | 9.17 | 9.17 | 10.30 ± 3.58 | in band |
| throw_ins | 22.57 | 22.57 | 42.72 ± 8.92 | out, OI-100 (RUN 76) |
| goal_kicks | 10.35 | 10.35 | 17.15 ± 4.20 | out, DD-85 without change: line exits, not keeper choice |
| free_kicks | 21.77 | 21.77 | 29.45 ± 6.81 | out by 0,87 |
| offsides | 1.60 | 1.60 | 4.26 ± 2.40 | out, DD?-88 |
| clearances | 20.13 | 20.13 | 29.53 ± 8.65 | out, DD?-89 |
| interceptions | 49.75 | 49.75 | 89.86 ± 13.97 | not comparable |
| saves | 4.27 | 4.27 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 2.48 | 2.48 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.27 | 5.27 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Golden L0 base/instructed/cup regenerated (cup seed 166 unchanged); golden L1
and all seed scans (44, 42, 166, 43) unchanged. The chronicle changes, not
the game: all other rows are bit-identical to 219.

## The measurement of 219 (2026-11-26, opencode)

Same command and bands as 218. One bump only: DD-81 removes the hard gate
`PASS_FREEDOM_CM` from ground pass options. The marked mate
stays a choice and space grades it with the `freedom_share` ADR-040 already
used; no number, weight or threshold was chosen by looking at the table
(A5-bis). The twin `a_marked_mate_is_still_a_pass_option` is red with the
gate and green without. **10 of 20 comparable** (was 11): the pass
volume is not closed by this fix, and `goals` is out by 0,008 from the
upper band (4,330 against 4,322). Neither of these two rows was
"adjusted": the decision was about the choice model, not the measurement.

| metric | 219 | 218 | real | note |
|---|---|---|---|---|
| goals | 4.33 | 4.00 | 2.68 ± 1.65 | out by 0,008, not tuned |
| own_goals | 0.20 | 0.20 | 0.10 ± 0.31 | in band |
| shots | 26.55 | 26.77 | 24.60 ± 5.46 | in band |
| shots_on_target | 8.17 | 8.12 | 8.69 ± 3.22 | in band |
| penalties | 0.13 | 0.17 | 0.33 ± 0.56 | in band |
| passes | 1137.20 | 1138.15 | 887.68 ± 122.81 | out, volume open (DD-82) |
| passes_accurate | 1056.60 | 1060.28 | 739.17 ± 124.79 | out, volume open (DD-82) |
| crosses | 7.45 | 7.13 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 4.87 | 4.38 | 38.14 ± 12.98 | out, DD?-86 |
| ground_duels | 158.58 | 156.50 | 182.63 ± 27.54 | in band |
| take_ons_won | 7.98 | 8.48 | 16.03 ± 5.67 | out, definition closed by DD-84 at 220 |
| fouls | 21.42 | 20.65 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.15 | 2.38 | 3.97 ± 1.96 | in band |
| red_cards | 0.28 | 0.20 | 0.24 ± 0.49 | in band |
| corners | 9.17 | 9.23 | 10.30 ± 3.58 | in band |
| throw_ins | 22.57 | 22.37 | 42.72 ± 8.92 | out, DD?-83 |
| goal_kicks | 10.35 | 11.07 | 17.15 ± 4.20 | out, DD?-85 |
| free_kicks | 21.77 | 21.00 | 29.45 ± 6.81 | out, DD?-88 |
| offsides | 1.60 | 1.57 | 4.26 ± 2.40 | out, DD?-88 |
| clearances | 20.13 | 20.20 | 29.53 ± 8.65 | out, DD?-89 |
| interceptions | 49.75 | 47.87 | 89.86 ± 13.97 | not comparable |
| saves | 4.27 | 4.52 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 2.48 | 2.27 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.27 | 5.15 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

Golden L0 base/instructed/cup regenerated (first cup seed 43 → 166),
golden L1 updated, GUI seed 42 unchanged. The economic finding is
that the hard gate barely affected the count: the model was wrong for doctrine
(a choice taken from the player), not because it produced excess
passes. The residual volume remains a question of definition and
live-ball time, not of a threshold to lower.

## DD-86: the contested loft stays a choice (2026-11-26, opencode)

The `aerial_duels` row (4,87 against 38,14 ± 12,98) does not close a definition
difference and must not be tuned: the source is reproduced exactly (28.985
Wyscout records `eventId 1 / subEventId 10` over 380 matches, halved because
the report records both contenders), and the tags say only outcome and
accuracy, not physical contact. The engine emits the duel only with two
bodies in reach in the same sub-step of the tick; with current perception
the recoverable tank is +0,62 duels/match (SIM 216, mechanics
unchanged at 220), not the ~33 missing ones. Reopening ADR-081's option B would give
12,12 duels and destroy the wingers' foot guard.

With LUNA the passer chooses HOW to play, not whether he will win the air. The
real-match datum removes the veto's premise: on 6.639 contests with a high
pass/cross in the preceding five seconds, the team that kicked wins
2.384/6.073 = 39,26% of decided outcomes (robust: 39,22% weighing individual
records, 39,28%/39,41% with 0,5/1 s matching windows, 39,55% with
the first pass). The player lofts even when he loses the contest, so
`read.rs:1691-1698`'s `sure = 0` was neither perception (ADR-062) nor a rule, but
a clamp on the HOW: DD-81 had already removed the same kind of gate on the
ground pass.

SIM 221 keeps the option: the branch `wins()` forbade is graded by the
share of imagined aerial strength of one's own man over that of the best
opponent arriving at the landing; the already won branch stays unchanged.
No new constant (`freedom_share` pattern, ADR-040). ADR-081 option C, the
exactly read drop point and perception gates stay unchanged. The 39,26% did not enter
the model (A5-bis). The 42..101 measurement is below; the 40,0% of real duels
following a restart remains a separate cause, recorded here and not resolved by this bump.

## DD-85: the goal kick is told at the whistle, not after the keeper's choice (2026-11-26, opencode)

The open question on `goal_kicks` (10,35 against 17,15 ± 4,20) asked whether to
fix the keeper model that would play short in 96/111 goal kicks,
or whether to close the row as a definition difference. **Neither of the two
was implemented.**

The source is reproduced exactly: `tools/ds-reference/src/wyscout.rs:91,185-192`
counts `subEventId=34` without filters on `eventId` or tags; on the local raw
(647.372 events, 380 matches) there are 6.518 goal kicks, 6.518/380 = 17,153,
the report average. The engine's emission is complete (111/111 assigned and emitted,
RUN 66) and has a single point, `plugins/referee.rs:707-724`, at the whistle: the
keeper's choice (`set_pieces.rs:241-303`, `read.rs:1903-1939`) comes
after, so it cannot change the goal-kick count. With LUNA the keeper
chooses HOW to take the kick, but a goal kick is Law 16: it is the fact that the ball
left the goal line after an attacker's touch, not his decision.

The premise of 96/111 short passes was the double telling already removed by
DD-90/SIM 218: the `Pass` 41 ticks after the `GoalKick` was the second label
of the same kick. Even RUN 66's "10,4% real within 10 s" is not
reproducible on the dump: with an explicit definition, passes by the same
taker within 10 s are 498/6.518 = 7,64% (3,71% if `sub=85`, 1,15% if it is the
first event). The report does not record GoalKick and Pass for the same kick:
the following pass starts from another position and is a new action.
Closing as a "definition difference" is therefore false: source and engine
count the same nominal act and Law 16 is implemented (`referee.rs:179-201`).

What remains is a dynamics difference, not a record one: 19,52 goal-line exits per
match in the engine (10,35 goal kicks + 9,17 corners) against 27,45 real
(17,15 + 10,30), with a goal-kick share of 53,0% against 62,5%. Corners are in band:
it is not a generic defect of exits. It must be investigated with a probe on the last
touch and on exits (OI-100), not with a threshold read from the table
(A5-bis). **No model change, no `SIM_VERSION` bump, no
golden, seed or guard to regenerate.** Full report in
`target/opencode-log.md`, RUN 78.

## DD-83: throw-ins are closed neither by lookahead nor by DD-76 (2026-11-26, opencode)

The open question on `throw_ins` (22,57 against 42,72 ± 8,92) proposed either making the throw worth only the mate's best next ground play, or closing OI-100 as a declared consequence of DD-76. **Neither was implemented.**

The first reintroduces lookahead in the lofted branch that ADR-101 §Consequences excludes and DD-76 had already revoked after measuring corners 18,97 and own goals 0,47 (RUN 17); besides, it does not teach the sideline exit, because `lofted_missed_at` sees only one's own goal, not the touchline. The second misattributes the cause: DD-76 explains the drop 33,17 → 19,37, but the gap existed before, 42,72 − 33,17 = 9,55 throw-ins/match, when the duels sending it out were already 2,4% (RUN 20).

The second also rests on an invalid comparison: the 31,2% of duels before a throw-in, cited in this same table and in RUN 65 as "Wyscout" (not StatsBomb), is the distribution of any event in a time window with a median gap of 10,11 s, not the attribution of the action that sent the ball out; the engine's 2,6% is instead the last true touch. The two percentages must not be compared and no rule can be derived from them. DD-76 covers only the historical drop 33,17 → 19,37, while the structural gap (42,72 − 33,17 = 9,55/match) existed before. Emission is complete (RUN 20, 37, 65: every exit has its `ThrowIn`) and the option of kicking into touch exists and is green (`pressed_with_nothing_on_he_puts_it_into_touch`): with LUNA no choice is missing. The cause of the residue remains unknown: a rule on duels would require a dataset recording the exit itself, not event proximity. OI-100 stays open with this source correction; no behavior or `SIM_VERSION` changes. Full report in `target/opencode-log.md`, RUN 76.

## DD-82: dead time does not explain pass volume (2026-11-26, opencode)

The open question on `passes` and `passes_accurate` was whether to add stoppages
after fouls, injuries and substitutions to bring the engine's live time to the ~57′
cited in RUN 35. The timestamps of the local raw Wyscout (647.372 events, 380
matches) disprove the premise: the median restart → first action delay is
2,85 s for a throw-in, 3,70 s for a free kick, 4,69 s for a corner and
3,72 s for a goal kick, already close to the engine's 4-7 s. Adding goals and
merging overlapping intervals, real dead time is **8,70 min/match**
out of 95,56 elapsed minutes, hence **86,86 minutes of live ball**; with the
stricter definition (up to the next pass) dead time rises to about
13,9 minutes. The engine already has 14,72 dead minutes and 84,25 live ones (RUN 35,
previous SIM): adding stoppages does not bring the measurement closer, it moves it away.
The "~57′" has no source in `L0-match/reference/` and is contradicted by local data.

The delegated decision is therefore **not to change the model**: no invented
second, no threshold, no `SIM_VERSION` bump. `passes` stays comparable, because both
report and engine count pass attempts per match,
and stays out of band with a known cause in choice rhythm: 337,58 chains against about 200
possessions per team, with 4,45 passes per chain already corrected (RUN 35, probe B).
The rate is 13,50 passes/live minute in the engine against 10,22 real.
The cause must be taken with a separate DD on the number of possessions, not on the clock.
No number was chosen by looking at the table (A5-bis); the full report is in
`target/opencode-log.md`, RUN 75.

## The measurement of 218 (2026-11-26, opencode)

Same command and bands as 217. One bump only: a restart kick played to a mate was told twice (`GoalKick`/`Corner`/`ThrowIn`/`FreeKick` at the whistle and `Pass` on landing); the local raw Wyscout has no pair with the same positions over 37.861 restarts, so the second event was double counting, not a different definition. No number chosen by looking at the table (A5-bis). **11 of 20 comparable, unchanged from 217.**

| metric | 218 | 217 | real | note |
|---|---|---|---|---|
| passes | 1138,15 | 1175,30 | 887,68 ± 122,81 | out, DD?-81/82 (was +287,62, now +250,47) |
| passes_accurate | 1060,28 | 1092,35 | 739,17 ± 124,79 | out, DD?-81 (was +353,18, now +321,11) |
| crosses | 7,13 | 8,40 | 33,83 ± 8,78 | not comparable; drops with restart passes |
| all other 19 rows | unchanged | see 217 | — | 11 in band, 9 out |

The double telling was one of the items of the old OI-100 ("too many passes"): it is closed here as an event error, not as tuning. The eight open questions (DD?-81..86, 88..89) remain open.

## The measurement of 217 (2026-11-26, opencode)

Same command and bands as 216. One bump only: the jockey branch did not record the `TakeOn` won by the carrier, while the challenge branch does; ADR-086 asks for the same reading for every act. No number adjusted (A5-bis). **11 of 20 comparable, unchanged from 216.**

| metric | 217 | 216 | real | note |
|---|---|---|---|---|
| goals | 4.00 | 4.00 | 2.68 ± 1.65 | in band |
| own_goals | 0.20 | 0.23 | 0.10 ± 0.31 | in band |
| shots | 26.77 | 26.53 | 24.60 ± 5.46 | in band |
| shots_on_target | 8.12 | 7.97 | 8.69 ± 3.22 | in band |
| penalties | 0.17 | 0.15 | 0.33 ± 0.56 | in band |
| passes | 1175.30 | 1175.82 | 887.68 ± 122.81 | out, DD?-81/82 |
| passes_accurate | 1092.35 | 1091.70 | 739.17 ± 124.79 | out, DD?-81 |
| crosses | 8.40 | 8.25 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 4.38 | 4.67 | 38.14 ± 12.98 | out, DD?-86 |
| ground_duels | 156.50 | 157.10 | 182.63 ± 27.54 | in band |
| take_ons_won | 8.48 | 8.35 | 16.03 ± 5.67 | out, DD?-84 (definition) |
| fouls | 20.65 | 21.53 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.38 | 2.37 | 3.97 ± 1.96 | in band |
| red_cards | 0.20 | 0.18 | 0.24 ± 0.49 | in band |
| corners | 9.23 | 9.43 | 10.30 ± 3.58 | in band |
| throw_ins | 22.37 | 22.75 | 42.72 ± 8.92 | out, DD?-83 |
| goal_kicks | 11.07 | 10.65 | 17.15 ± 4.20 | out, DD?-85 |
| free_kicks | 21.00 | 21.75 | 29.45 ± 6.81 | out by 1,64 (was 0,89) |
| offsides | 1.57 | 1.55 | 4.26 ± 2.40 | out by 0,29 |
| clearances | 20.20 | 20.77 | 29.53 ± 8.65 | out by 0,68 (was 0,11) |
| interceptions | 47.87 | 49.00 | 89.86 ± 13.97 | not comparable |
| saves | 4.52 | 4.47 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 2.27 | 2.38 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.15 | 5.03 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

The very small movement of the rows is not tuning: no number was chosen by looking at the table, and the two rows moving away (free kicks, clearances) stay with the already open DD?s.

## The measurement of 216 (2026-11-26, opencode)

Same command (`cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101`), bands corrected by T11 (`saves`) and T14-bis (stoppage: lower bound, not comparable). One bump for three decisions: DD-8 (the kick behind his own goal is a corner, not a free landing), DD-9 (the wait is worth it only if the man making the option available moves toward it) and DD-10 (the corner's risk is read where the cross arrives, at the area line, not as a shot from the flag). DD-9 emerged because DD-8 removed the seed 42 keeper's easy exit and revealed 343 still ticks in `Hold`; DD-10 emerged because the value at the flag made the corner safer than a 50 m throw-in. None of the three was tuned by looking at the measurement.

| metric | 216 | 215 | real | note |
|---|---|---|---|---|
| goals | 4.00 | 7.28 | 2.68 ± 1.65 | in band |
| own_goals | 0.23 | 0.52 | 0.10 ± 0.31 | in band |
| shots | 26.53 | 34.70 | 24.60 ± 5.46 | in band |
| shots_on_target | 7.97 | 12.08 | 8.69 ± 3.22 | in band |
| penalties | 0.15 | 0.23 | 0.33 ± 0.56 | in band |
| passes | 1175.82 | 1132.78 | 887.68 ± 122.81 | out, OI open (RUN 35/66) |
| passes_accurate | 1091.70 | 1043.28 | 739.17 ± 124.79 | out, same clue |
| crosses | 8.25 | 16.58 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 4.67 | 6.93 | 38.14 ± 12.98 | out, secondary to ADR-081 (choice C) |
| ground_duels | 157.10 | 161.62 | 182.63 ± 27.54 | in band |
| take_ons_won | 8.35 | 8.37 | 16.03 ± 5.67 | out, DD/ADR definition, not a threshold to tweak |
| fouls | 21.53 | 22.10 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.37 | 2.52 | 3.97 ± 1.96 | in band |
| red_cards | 0.18 | 0.32 | 0.24 ± 0.49 | in band |
| corners | 9.43 | 27.72 | 10.30 ± 3.58 | in band: DD-8/DD-10 close the 215 clue |
| throw_ins | 22.75 | 19.18 | 42.72 ± 8.92 | out, unchanged open cause |
| goal_kicks | 10.65 | 10.70 | 17.15 ± 4.20 | out |
| free_kicks | 21.75 | 22.55 | 29.45 ± 6.81 | out by 0,89 |
| offsides | 1.55 | 1.93 | 4.26 ± 2.40 | out by 0,31 |
| clearances | 20.77 | 42.35 | 29.53 ± 8.65 | out by 0,11 |
| interceptions | 49.00 | 51.37 | 89.86 ± 13.97 | not comparable |
| saves | 4.47 | 5.60 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 2.38 | 4.27 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 5.03 | 6.53 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

**In band with corrected bands: 11 of 20 comparable** (9 out: passes, accurate passes, aerial duels, take-ons won, throw-ins, goal kicks, free kicks, offsides, clearances; 4 rows not comparable). Compared with 215, goals, own goals, shots and shots on target entered the band; corners and fouls were already inside. Offsides (1,93 → 1,55, out by 0,31) and clearances (42,35 → 20,77, out by 0,11) left. Base, instructed and cup golden regenerated; cup seeds 59 → 43, 90′ draw 56 → 42, 90′ win 42 → 45, shootout-only 59 → 43, offside header 97 → 50; the small-season L1 golden changed. The GUI window's seed went from 42 to 43 because 42 no longer produces offsides with the default choices.

## The measurement of 215 (2026-11-26, opencode)

Same command (`cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101`), bands corrected by T11 (`saves`) and T14-bis (stoppage not comparable). One bump for six decisions applied together: DD 1 (the staggered scan is a latency floor, not an additive term), DD 2 (the receiver's space grades the gain of the pass and the loft), DD 3 (the offside line must be read, not only projected), DD 4 (no amendment to ADR-081: choice C stays, the residue is upstream), DD 5 (the defender may clear even behind his own goal line) and DD-6 (the wait exists only if the imagined scene changes). The six were not measured one by one: a metric's row must not be attributed to a single DD without a bisection of the measurements.

| metric | 215 | 214 | real | note |
|---|---|---|---|---|
| goals | 7.28 | 4.07 | 2.68 ± 1.65 | out and nearly doubled: to investigate as a possible bug, not to tune |
| own_goals | 0.52 | 0.27 | 0.10 ± 0.31 | out and doubled: to investigate as a possible bug |
| shots | 34.70 | 27.60 | 24.60 ± 5.46 | out |
| shots_on_target | 12.08 | 9.35 | 8.69 ± 3.22 | out by 0,17 |
| penalties | 0.23 | 0.22 | 0.33 ± 0.56 | in band |
| passes | 1132.78 | 1524.25 | 887.68 ± 122.81 | out, but 391 fewer: DD 2 reduced the imagined gain, the residue's cause stays open (RUN 35/66) |
| passes_accurate | 1043.28 | 1383.45 | 739.17 ± 124.79 | out, same clue as passes |
| crosses | 16.58 | 7.50 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 6.93 | 5.93 | 38.14 ± 12.98 | out, secondary to DD 4: DD 5 did not move it; ADR-081 choice C stays |
| ground_duels | 161.62 | 201.03 | 182.63 ± 27.54 | in band |
| take_ons_won | 8.37 | 8.80 | 16.03 ± 5.67 | out, DD/ADR definition, not a threshold to tweak |
| fouls | 22.10 | 26.92 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.52 | 2.95 | 3.97 ± 1.96 | in band |
| red_cards | 0.32 | 0.30 | 0.24 ± 0.49 | in band |
| corners | 27.72 | 6.52 | 10.30 ± 3.58 | out, worsened from 214: DD 5 added the exit behind the goal but the measurement did not improve; investigate as a bug first |
| throw_ins | 19.18 | 19.37 | 42.72 ± 8.92 | out, unchanged: DD 2's grading did not affect wide play as hoped |
| goal_kicks | 10.70 | 13.40 | 17.15 ± 4.20 | out |
| free_kicks | 22.55 | 32.72 | 29.45 ± 6.81 | out by 0,09 |
| offsides | 1.93 | 7.63 | 4.26 ± 2.40 | in band: DD 3's perception gate closed the 214 clue |
| clearances | 42.35 | 23.93 | 29.53 ± 8.65 | out |
| interceptions | 51.37 | 93.97 | 89.86 ± 13.97 | not comparable |
| saves | 5.60 | 5.72 | 6.70 ± 2.82 | in band with T11 |
| stoppage_first_half_min | 4.27 | 2.90 | ≥1.49 ± 1.35 | not comparable (T14-bis) |
| stoppage_second_half_min | 6.53 | 4.91 | ≥4.08 ± 1.61 | not comparable (T14-bis) |

**In band with corrected bands: 7 of 20 comparable** (13 out: goals, own goals, shots, shots on target, passes, accurate passes, aerial duels, take-ons won, corners, throw-ins, goal kicks, free kicks, clearances); 4 rows not comparable (crosses, interceptions, the two stoppages). Compared with 214 only offsides entered the band; goals, own goals, shots, shots on target, goal kicks, free kicks and clearances left. No number was chosen by looking at the measurement (A5-bis); every out-of-band row stays a clue to investigate as a possible bug before any tuning. Golden and seeds regenerated: base, instructed and cup changed; cup seeds 57 → 59, 90′ draw 50 → 56, shootout-only 57 → 59, offside header 45 → 97; the small-season L1 golden changed.

## The measurement of 214 (2026-11-26, opencode)

Same command (`cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101`), bands corrected by T11 (`saves`) and T14-bis (stoppage: lower bound, not comparable). Two independent fixes: the first touch recognizes its own line from the receiver's identity, and a second beaten man does not erase the first take-on.

| metric | 214 | real | note |
|---|---|---|---|
| goals | 4.07 | 2.68 ± 1.65 | in band |
| own_goals | 0.27 | 0.10 ± 0.31 | in band, unchanged from 213: attribution does not change the count in these 60 seeds |
| shots | 27.60 | 24.60 ± 5.46 | in band |
| shots_on_target | 9.35 | 8.69 ± 3.22 | in band |
| penalties | 0.22 | 0.33 ± 0.56 | in band |
| passes | 1524.25 | 887.68 ± 122.81 | out, OI open |
| passes_accurate | 1383.45 | 739.17 ± 124.79 | out, OI open |
| crosses | 7.50 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 5.93 | 38.14 ± 12.98 | out, OI-102 open |
| ground_duels | 201.03 | 182.63 ± 27.54 | in band |
| take_ons_won | 8.80 | 16.03 ± 5.67 | out: 8.72 → 8.80, the guard closes the loss of the first dribble but does not close the band (definition by DD) |
| fouls | 26.92 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.95 | 3.97 ± 1.96 | in band |
| red_cards | 0.30 | 0.24 ± 0.49 | in band |
| corners | 6.52 | 10.30 ± 3.58 | out, unchanged from 213 |
| throw_ins | 19.37 | 42.72 ± 8.92 | out, OI open |
| goal_kicks | 13.40 | 17.15 ± 4.20 | in band |
| free_kicks | 32.72 | 29.45 ± 6.81 | in band |
| offsides | 7.63 | 4.26 ± 2.40 | out, OI open |
| clearances | 23.93 | 29.53 ± 8.65 | in band |
| interceptions | 93.97 | 89.86 ± 13.97 | not comparable |
| saves | 5.72 | 6.70 ± 2.82 | in band with T11 (before 9.37 ± 3.37, band inflated by the GOAL tag) |
| stoppage_first_half_min | 2.90 | ≥1.49 ± 1.35 | not comparable (T14-bis): real = last Wyscout event, engine = whistle |
| stoppage_second_half_min | 4.91 | ≥4.08 ± 1.61 | not comparable (T14-bis): same |

**In band with corrected bands: 13 of 20 comparable** (7 out: passes, accurate passes, aerial duels, take-ons won, corners, throw-ins, offsides); 4 rows not comparable (crosses, interceptions, the two stoppages). 213's 14 of 22 is not a comparable scenario: T11 changed the saves band and T14-bis removed the two stoppage rows from the comparison. No number was chosen by looking at the measurement. The only golden changed is `EXPECTED_INSTRUCTED`; base golden, cup, seeds (cup 57, 90′ draw 50, shootout 57, offside header 45) and golden L1 are bit-identical to 213 (`cargo test --release --workspace` and `cup_seed_scan` green).

## The measurement of 213 (2026-11-25, DD-76)

Same command, same band; comparison with the measurement of 212.

| metric | 213 | real | note |
|---|---|---|---|
| goals | 4.07 | 2.68 ± 1.65 | in band |
| own_goals | 0.27 | 0.10 ± 0.31 | in band |
| shots | 27.60 | 24.60 ± 5.46 | in band |
| shots_on_target | 9.35 | 8.69 ± 3.22 | in band |
| penalties | 0.22 | 0.33 ± 0.56 | in band |
| passes | 1524.25 | 887.68 ± 122.81 | out, OI open |
| passes_accurate | 1383.45 | 739.17 ± 124.79 | out, OI open |
| crosses | 7.50 | 33.83 ± 8.78 | not comparable |
| aerial_duels | 5.93 | 38.14 ± 12.98 | out, OI-102 open |
| ground_duels | 201.03 | 182.63 ± 27.54 | in band |
| take_ons_won | 8.72 | 16.03 ± 5.67 | out, OI open |
| fouls | 26.92 | 26.00 ± 6.69 | in band |
| yellow_cards | 2.95 | 3.97 ± 1.96 | in band |
| red_cards | 0.30 | 0.24 ± 0.49 | in band |
| corners | 6.52 | 10.30 ± 3.58 | out, but 18.02 → 6.52: the revocation closed 210's clue, now corners are missing |
| throw_ins | 19.37 | 42.72 ± 8.92 | out, OI open |
| goal_kicks | 13.40 | 17.15 ± 4.20 | in band |
| free_kicks | 32.72 | 29.45 ± 6.81 | in band |
| offsides | 7.63 | 4.26 ± 2.40 | out, OI open |
| clearances | 23.93 | 29.53 ± 8.65 | in band |
| interceptions | 93.97 | 89.86 ± 13.97 | not comparable |
| saves | 5.72 | 6.70 ± 2.82 | in band after T11: the GOAL tag on keeper attempts is not a save |
| stoppage_first_half_min | 2.90 | ≥1.49 ± 1.35 | not comparable (T14-bis): real = last Wyscout event, engine = whistle |
| stoppage_second_half_min | 4.91 | ≥4.08 ± 1.61 | not comparable (T14-bis): same |

**In band: 213 → 14 of 22** (212 was 9 of 22). DD-73's revocation brought corners from 18.02 to 6.52. With T11 `saves` returns (5.72 against 6.70 ± 2.82); with T14-bis the two stoppage rows are no longer comparable (real band = lower bound of the last Wyscout event, engine = whistle) and OI-101 stays open as a referee model, not as a band gap. Every out-of-band metric remains a clue with its cause, not a tweaked threshold.

**Cause:** not a tuning but a revocation of DD-73. The lofted branch had been added to OI-116's lookahead although ADR-101 §Consequences excludes it, and the imagined gain included a next play that may not happen: `lofted_missed_at` sees only his own goal, not the exit from the field. The receiver keeps all his options; only the gain the passer imagines changes. The guard `a_long_ball_does_not_read_past_the_landing` closes the case with an identical scene.

## The measurement of 212 (2026-11-25, DD-75)

Same command, same band; comparison with the measurement of 211.

| metric | 211 | 212 | real | note |
|---|---|---|---|---|
| stoppage_first_half_min | 3.45 | 3.17 | ≥1.49 ± 1.35 | not comparable: real = last Wyscout event, engine = whistle |
| stoppage_second_half_min | 5.92 | 5.81 | ≥4.08 ± 1.61 | not comparable: same |
| goals | 5.23 | 5.38 | 2.68 ± 1.65 | stays out |
| corners | 18.08 | 18.02 | 10.30 ± 3.58 | stays out, open clue |
| saves | 5.08 | 5.27 | 9.37 ± 3.37 | stays out |

**In band: 212 → 9 of 22**, as at 211 (10 after T11: the `saves` band was inflated by the GOAL tag on keeper attempts, not by the engine). The cause is a rule (Law 7.3), not a tuning; the guard `the_knock_and_his_change_are_one_stoppage` closes the double count. The two stoppage rows are no longer read as a band gap: the real band is the lower bound of the last Wyscout event (1.488/4.083 min over 380 matches), the engine measures the whistle; OI-101 stays open as a referee-behavior model, not as a difference between two measurements of the same fact.

## The measurement of 211 (2026-11-25, DD-74)

Same command, same band; the comparison is with the measurement of 209 (`target/opencode/run23-g-base209.txt`), because 210 had not been measured on its own before the rebound fix.

| metric | 209 | 211 | real | note |
|---|---|---|---|---|
| shots | 38.73 | 30.50 | 24.60 ± 5.46 | just out (limit 30.06) |
| throw_ins | 17.77 | 33.32 | 42.72 ± 8.92 | just out (limit 33.80) |
| corners | 7.73 | 18.08 | 10.30 ± 3.58 | the corners clue stays open |
| saves | 6.75 | 5.08 | 9.37 ± 3.37 | leaves the band (limit 6.00) |
| goals | 4.87 | 5.23 | 2.68 ± 1.65 | stays out |
| aerial_duels | 6.82 | 8.97 | 38.14 ± 12.98 | stays out |

**In band: 211 → 9 of 22** (the two metrics the reference declares non-comparable, crosses and interceptions, stay excluded). SIM 211's cause is not a tuning but a rule: the block gives possession to the defenders; the guard on the recordings (`the_shooter_waits_after_a_block`) closes the double possession. The corners and saves clue stays for the next step.

## The measurement of 210 (2026-11-25, DD-71)

Same command and same band; the measurement is the one taken above 207 (HANDOFF §4 A0, opencode RUN 17), on engine 210.

| metric | 207 | 210 | real | cause | bug or tuning |
|---|---|---|---|---|---|
| corners | 7.23 | 18.97 | 10.31 ± 3.58 | the loft looks one step ahead: more high balls end up on the back line; who sends them and who touches them last is the open clue (RUN 17: `receiver_best_pass` also counts the receiver's lofts) | downstream bug, to investigate |
| goals | 4.98 | 6.93 | 2.68 ± 1.65 | every high ball in the box becomes a shot (T29 closed, the choice remains) | stays out |
| own_goals | 0.23 | 0.47 | 0.10 ± 0.31 | more high balls in our own box | stays out |
| shots | 42.7 | 49.4 | 24.60 ± 5.46 | as above | stays out |
| aerial_duels | 6.6 | 11.0 | 38.14 ± 12.98 | more high balls played, but the contest stays in the tick | stays out |
| throw_ins | 19.1 | 33.4 | 42.72 ± 8.92 | more balls going out on the back line | at the edge of the band |

**In band: 210 → 10 of 22** (12 at 207). No number chosen by looking at the metric: the loft's lookahead uses the same measure as the ground pass (ADR-052, OI-116 A). The next clue is the corner: too many high balls go out, and the chain must be sought in the recordings before touching the engine.

## The measurement of 207 (2026-11-25)

In his own box the first touch goes sideways (T9, opencode RUN 10).

| metric | 206 | 207 | real | cause | bug or tuning |
|---|---|---|---|---|---|
| own_goals | 0.90 | 0.23 | 0.10 ± 0.31 | the undamped ball ran toward its own line (fixed) | bug, fixed: in band |
| goals | 5.48 | 4.98 | 2.68 ± 1.65 | part were own goals; the rest: shots ×1.7 (T30, OI-100) | stays out |
| corners | 10.88 | 7.23 | 10.30 ± 3.58 | fewer balls played to the back line by our own defenders | in band |

**In band: 207 → 12 of 22** (counted as at 206, interceptions included: 11 at 206).

## The measurement of 206 (2026-11-25)

Dribbling is beating the man (opencode RUN 15). On 42..101 only the successful-dribble count changes, every other metric is identical to the figure.

| metric | 205 | 206 | real | cause | bug or tuning |
|---|---|---|---|---|---|
| take_ons_won | 25.98 | 9.73 | 16.03 ± 5.67 | counted at contact, not at beating the man (fixed); how often one tries to beat the man remains | bug, fixed; the rest to investigate |

**In band: 206 → 10 of 22**, as 205.

## The measurement of 205 (2026-11-24, DD-68)

Same command and band. **10 of 22** (shots_on_target, penalties, fouls, yellow_cards, red_cards, corners, goal_kicks, free_kicks, clearances, saves); goals 5.48, own goals 0.9, shots 42.92, on target 11.13, passes 1628.97, aerial duels 7.92, ground duels 210.83, dribbles 25.98, clearances 22.77, throw-ins 17.82, offsides 9.25, stoppage 7.22/6.75. No number adjusted. Aerial duels 6.15 → 7.92: the contest in the tick exists, but few high balls are played (crosses 8.7 against 33.8 real, the metric `ds-reference` does not compare): **new clue, the choice of the high ball** (loft, cross) must be sought as a bug in the passer's thinking.

## The measurement of 204 (2026-11-24, DD-65)

Same command and band. **10 of 22** (shots_on_target, penalties, fouls, yellow_cards, red_cards, corners, goal_kicks, free_kicks, clearances, saves); goals 5.43, own goals 0.83, shots 42.37, on target 11.32, passes 1626.17, aerial duels 6.15, ground duels 213.62, dribbles 27.23, clearances 22.5, throw-ins 17.73, offsides 9.2, stoppage 7.17/6.74. No number adjusted. Shots on target return; clearances drop from 36.5 to 22.5 (in band). Still out, with 203's causes: goals, own goals, shots, passes, aerial duels (contest only in the same small step), ground duels and dribbles, throw-ins, offsides, stoppage (declared calibration). New symptom of excess goals: in the cup a shootout comes once in about 150 matches (real football about one in eight).

## The measurement of 203 (2026-11-24, DD-63)

Same command and band. **9 of 22** (penalties, fouls, yellow_cards, red_cards, corners, goal_kicks, free_kicks, clearances, saves); goals 5.5, own goals 0.78, shots 45.02, on target 11.92, passes 1583.57, aerial duels 6.08, ground duels 214.63, dribbles 26.53, fouls 27.27, yellows 3.1, reds 0.45, corners 8.67, throw-ins 18.37, free kicks 34.9, offsides 9.77, clearances 36.53, saves 7.47, stoppage 7.16/6.83. No number adjusted. Saves stay "in band" with T11's caveat (the real band also counts attempts on goals).

| Metric | Engine 203 | Out of band | Cause | Bug or tuning |
|---|---|---|---|---|
| goals, shots, on target | 5.5, 45.02, 11.92 | above | T29 (every high ball won in the opponent's box is a shot), T30 (the first-time choice on a poorer scene) | open bugs |
| own goals | 0.78 | above (×7) | after T1-T3 still to seek: failed control and carrying toward one's own goal (T9) | bug to investigate |
| passes, successful | 1583.57, 1434.38 | above (×1.8) | T17 (restarts played as a ball in motion); T12 disproved by RUN 33 (restarts are not counted as Pass) | open bugs |
| aerial duels | 6.08 | below (×0.14) | T29 (headed clearance imposed, also on a mate's pass), the duel only in the same small step | open bugs |
| ground duels, dribbles | 214.63, 26.53 | above | since 203 (T32) the carrier stays on the ball for his decision time and suffers more challenges | to investigate |
| throw-ins | 18.37 | below (×0.46) | still bodies inside the field, headed clearance always straight | bug to investigate |
| offsides | 9.77 | above (×2.5) | T23 (the block's forwards on the line by construction) | open bug |
| stoppage | 7.16/6.83 | above | T15 fixed; the model remains: the engine adds all time lost, referees about half (OI-101) | declared calibration |

## The measurement of 202 (2026-11-24, DD-62)

Same command and band. **6 of 22** (penalties, ground_duels, fouls, red_cards, goal_kicks, saves); goals 7.38, own goals 1.03, shots 43.45, on target 20.3, passes 1832.7, fouls 29.87, yellows 1.37, reds 0.53, saves 11.62, offsides 15.38, stoppage 8.86/8.48. No number adjusted. Compared with 201 the goal has the ball's size (posts and crossbar one radius outside, Law 1): goals 7.78 → 7.38, saves 13.3 → 11.62 (in band again). The Laws' checks (`laws_hold`, 100 matches) are clean.

Every out-of-band row is a clue to follow in the events of distant matches (Third phase, point 3). Where the column says "to investigate", the causal chain has not yet been sought on this engine: the written cause is the hypothesis or the OI covering it, not a conclusion.

| Metric | Real ± | Engine 202 | Out of band | Cause | Bug or tuning |
|---|---|---|---|---|---|
| goals | 2.68 ± 1.65 | 7.38 | above (×2.8) | the chain of too many shots and the shot too accurate (OI-100) | to investigate |
| own goals | 0.10 ± 0.31 | 1.03 | above (×10) | clearance under pressure and deflections toward one's own goal (OI-100) | audit 2026-11-24: bug (a) `check_goal_line` does not call `keeper_meets_the_shot` for non-shot balls; bug (b) `play_clearance` without `played_by` misattributes the last touch. Fix (a) main candidate; watch `saves` upper limit |
| shots | 24.6 ± 5.46 | 43.45 | above | too many shots from the passing and counter chain (OI-100) | to investigate |
| shots on target | 8.69 ± 3.22 | 20.3 | above | follows shots; share on target 47% (real 35%) | to investigate |
| passes | 887.7 ± 122.8 | 1832.7 | above (×2.1) | too many passes and too many intercepted (OI-100) | to investigate |
| successful passes | 739.2 ± 124.8 | 1512.2 | above | follows passes (share 82.5%, real 83.3%) | follows passes |
| aerial duels | 38.14 ± 12.98 | 13.2 | below | few high balls contested (OI-102, cause closed, gap open) | to investigate |
| successful dribbles | 16.03 ± 5.67 | 22.02 | above, at the edge | the carrier attacks the man too often (OI-103) | to investigate |
| yellows | 3.97 ± 1.96 | 1.37 | below | the tactical foul stopping a promising action is not booked (Law 12) | to investigate, bug candidate |
| corners | 10.3 ± 3.58 | 15.77 | above | the chain of too many shots (OI-100) | to investigate |
| throw-ins | 42.72 ± 8.92 | 13.83 | below (×0.3) | duels and misplaced passes that do not send the ball out; since 200 out only for the whole ball | to investigate |
| free kicks | 29.45 ± 6.81 | 42.87 | above | fouls + offsides: the 15 offsides become free kicks (OI-112) | follows offsides |
| offsides | 4.26 ± 2.40 | 15.38 | above (×3.6) | the line read without perception error (OI-098/104) | to investigate |
| clearances | 29.53 ± 8.65 | 46.63 | above | the headed clearance remains a rule (ADR-064, step 2) | to investigate |
| stoppage, first half | 1.49 ± 1.35 | 8.86 | above | the engine adds all time lost, referees about half (OI-101) | to investigate |
| stoppage, second half | 4.08 ± 1.61 | 8.48 | above | as above (OI-101) | to investigate |

## The measurement of 201 (2026-11-24, DD-61)

Same command and band. **5 of 22** (penalties, ground_duels, fouls, red_cards, goal_kicks); goals 7.78, own goals 1.13, shots 43.58, on target 21.17, passes 1830.32, fouls 30.63, yellows 1.38, reds 0.48, saves 13.3, offsides 14.1, stoppage 9.33/8.66. No number adjusted.

## The measurement of 200 (2026-11-24, DD-60)

Same command and band. **7 of 22** (penalties, ground_duels, take_ons_won, fouls, red_cards, goal_kicks, saves); goals 6.53, own goals 0.82, shots 42.43, on target 19.7, passes 1854.2, fouls 31.4, yellows 1.45, reds 0.55, saves 12.47, offsides 14.73, stoppage 8.79/8.21. No number adjusted.

## The measurement of 199 (2026-11-24, DD-59)

Same command and band. **5 of 22** (penalties, ground_duels, fouls, red_cards, goal_kicks); goals 7.17, own goals 0.87, shots 45.03, on target 20.78, passes 1843.65, fouls 32.33, yellows 1.22, reds 0.67, saves 13.48, offsides 12.52, stoppage 8.87/9.08. No number adjusted.

## The measurement of 198 (2026-11-24, DD-58)

Same command and band. **7 of 22** (penalties, ground_duels, take_ons_won, fouls, red_cards, goal_kicks, saves); goals 6.95, own goals 0.83, shots 43.63, on target 20.15, passes 1829.75, fouls 30.68, yellows 1.42, reds 0.7, saves 12.72, offsides 12.78, stoppage 8.4/8.78. No number adjusted.

## The measurement of 192 (2026-11-23, DD-52/ADR-110)

Same command and tranche (60 matches), same band. No number adjusted.

| Metric | Real | Engine 191 | Inside? | Engine 192 | Inside? |
|---|---|---|---|---|---|
| goals | 2.68 | 9.78 | no | 10.82 | no |
| own_goals | 0.1 | 2.03 | no | 1.95 | no |
| shots | 24.6 | 36.82 | no | 39.48 | no |
| shots_on_target | 8.69 | 19.37 | no | 21.1 | no |
| penalties | 0.33 | 0.32 | yes | 0.28 | yes |
| passes | 887.68 | 1750 | no | 1701.87 | no |
| passes_accurate | 739.17 | 1443.07 | no | 1383.77 | no |
| aerial_duels | 38.14 | 9.13 | no | 7.58 | no |
| ground_duels | 182.63 | 147.82 | no | 172.07 | yes |
| take_ons_won | 16.03 | 19.5 | yes | 20.7 | yes |
| fouls | 26 | 23.83 | yes | 27.5 | yes |
| yellow_cards | 3.97 | 7.33 | no | 7.58 | no |
| red_cards | 0.24 | 0.5 | yes | 0.5 | yes |
| corners | 10.3 | 21.35 | no | 21.87 | no |
| throw_ins | 42.72 | 21.95 | no | 27.02 | no |
| goal_kicks | 17.15 | 18.45 | yes | 19.78 | yes |
| free_kicks | 29.45 | 31.45 | yes | 39.08 | no |
| offsides | 4.26 | 9.55 | no | 13.43 | no |
| clearances | 29.53 | 43.87 | no | 43.5 | no |
| saves | 9.37 | 13.1 | no | 14.25 | no |
| stoppage_first_half_min | 1.49 | 9.07 | no | 10.06 | no |
| stoppage_second_half_min | 4.08 | 8.66 | no | 9.93 | no |

**In band: 192 → 6 of 22** (penalties, ground duels, dribbles, fouls, reds, goal kicks). Ground duels enter, free kicks leave (offsides 13.4 + fouls 27.5). Measured variants: defense-only on the pass 6/22 (offsides 9.0); part 1 complete without run memory 5/22 (offsides 17.0).

## The measurement of 191 (2026-11-23, DD-51/ADR-109)

Same command and the same three tranches as 190 (42..61, 62..81, 82..101; 60 matches), same band. No number adjusted (A5-bis).

| Metric | Real | Engine 190 | Inside? | Engine 191 | Inside? |
|---|---|---|---|---|---|
| goals | 2.68 | 10.98 | no | 9.78 | no |
| own_goals | 0.1 | 2.32 | no | 2.03 | no |
| shots | 24.6 | 37.02 | no | 36.82 | no |
| shots_on_target | 8.69 | 19.6 | no | 19.37 | no |
| penalties | 0.33 | 0.42 | yes | 0.32 | yes |
| passes | 887.68 | 1743.95 | no | 1750 | no |
| passes_accurate | 739.17 | 1437.62 | no | 1443.07 | no |
| aerial_duels | 38.14 | 7.9 | no | 9.13 | no |
| ground_duels | 182.63 | 146.42 | no | 147.82 | no |
| take_ons_won | 16.03 | 18.7 | yes | 19.5 | yes |
| fouls | 26 | 24.47 | yes | 23.83 | yes |
| yellow_cards | 3.97 | 7.27 | no | 7.33 | no |
| red_cards | 0.24 | 0.67 | yes | 0.5 | yes |
| corners | 10.3 | 21.5 | no | 21.35 | no |
| throw_ins | 42.72 | 23.5 | no | 21.95 | no |
| goal_kicks | 17.15 | 17.27 | yes | 18.45 | yes |
| free_kicks | 29.45 | 32.72 | yes | 31.45 | yes |
| offsides | 4.26 | 10.27 | no | 9.55 | no |
| clearances | 29.53 | 42.27 | no | 43.87 | no |
| saves | 9.37 | 13.05 | no | 13.1 | no |
| stoppage_first_half_min | 1.49 | 10.01 | no | 9.07 | no |
| stoppage_second_half_min | 4.08 | 9.13 | no | 8.66 | no |

**In band: 191 → 6 of 22**, as 190 and 188. Goals 10.98 → 9.78, out of band. Temporary probe on 10 matches (42..51): in defense "staying" 74% → 72%, pressing 7.923 → 8.491 decisions (second man 1.289, third 469: before 0), marking 32.749 → 38.141. The third man and beyond stay in place in 97% of cases: with the same believed step, the nearer arrives first, so the danger he leaves is small; it is the right reading of the zone, not a cut. OI-100's lever is not here: 42% of decisions with the ball in flight remain, where the only option is to stay (next, SIM 192).

## The measurement of 197 (2026-11-24, DD-57)

Same command and band. **5 of 22** (penalties, ground_duels, fouls, red_cards, goal_kicks); goals 7.75, own goals 0.78, shots 47.83, passes 1833.95, fouls 31.75, yellows 1.28, reds 0.65, offsides 12.15, stoppage 9.12/9.22. No number adjusted.

## The measurement of 196 (2026-11-23, DD-55)

Same command and band. The defects of section A of the code audit, no new number. **In band: 196 → 6 of 22** (penalties, ground duels, successful dribbles, fouls 30.08, reds 0.73, goal kicks). Goals 9.28 → 7.65, own goals 1.25 → 0.95, shots 46.95 → 44.57, offsides 10.55 → 12.03 (now also by head), yellows 1.23, stoppage 9.18 / 8.49.

## The measurement of 195 (2026-11-23, DD-54)

Same command (`compare --seeds 42..101`, 60 matches in one pass), same band (real mean ± one standard deviation). No number adjusted by looking at the metric: braking comes from Harper et al. 2020, the knock threshold is reset with its grade 2 method (even seeds, verification on odd ones) and does not enter any of the 22 metrics.

| Metric | Real ± | 194 | 195 |
|---|---|---|---|
| goals | 2.68 ± 1.65 | 9.2 | 9.28 |
| own goals | 0.10 ± 0.31 | 1.05 | 1.25 |
| shots | 24.60 ± 5.46 | 48 | 46.95 |
| passes | 887.7 ± 122.8 | 1838 | 1843 |
| aerial duels | 38.1 ± 13.0 | 16.6 | 15.95 |
| ground duels | 182.6 ± 27.5 | — | 207.5 (in band) |
| fouls | 26.0 ± 6.7 | 35.2 | 35.93 |
| yellows | 3.97 ± 1.96 | 1.38 | 1.70 |
| reds | 0.24 ± 0.49 | 0.93 | 0.98 |
| offsides | 4.26 ± 2.40 | 9.98 | 10.55 |
| stoppage 1st/2nd half | 1.49 / 4.08 | — | 10.39 / 10.87 |

**In band: 195 → 4 of 22** (penalties, ground duels, successful dribbles, goal kicks), as 194. The gentler braking by 0.3 m/s² does not move any metric into band; stoppage (10 minutes per half) remains the lever of the `sim-193-law7-stoppage` branch.

## The measurement of 194 (2026-11-23, DD-53/ADR-111)

Same command as 190, three tranches 42..61, 62..81, 82..101 (60 matches), simple average; band = real mean ± one standard deviation. Each column adds a step to the previous one; the last is committed SIM 194. No number adjusted (A5-bis): every step is a correction of physics, reading or Law, kept even when the count goes down.

| Metric | Real | Interception | + acceleration | + long ball | + braking and Law 12 (194) |
|---|---|---|---|---|---|
| goals | 2.68 | 10.32 no | 9.88 no | 9.3 no | 9.2 no |
| own_goals | 0.1 | 2.07 no | 1.95 no | 1.38 no | 1.05 no |
| shots | 24.6 | 39.83 no | 39.67 no | 39.07 no | 48.47 no |
| shots_on_target | 8.69 | 19.93 no | 20.23 no | 20.03 no | 23.18 no |
| penalties | 0.33 | 0.33 yes | 0.47 yes | 0.38 yes | 0.32 yes |
| passes | 887.68 | 1702.22 no | 1685.02 no | 1677.2 no | 1837.58 no |
| passes_accurate | 739.17 | 1388.83 no | 1378.57 no | 1371.43 no | 1509.7 no |
| aerial_duels | 38.14 | 7.42 no | 7.2 no | 7.07 no | 16.6 no |
| ground_duels | 182.63 | 169.47 yes | 168.02 yes | 172.78 yes | 201.62 yes |
| take_ons_won | 16.03 | 20.98 yes | 19.55 yes | 19.98 yes | 20.37 yes |
| fouls | 26 | 27.42 yes | 26.97 yes | 27.05 yes | 35.15 no |
| yellow_cards | 3.97 | 7.68 no | 7.93 no | 8.6 no | 1.38 no |
| red_cards | 0.24 | 0.63 yes | 0.63 yes | 0.62 yes | 0.93 no |
| corners | 10.3 | 21 no | 20.95 no | 19.62 no | 20.48 no |
| throw_ins | 42.72 | 26.23 no | 25.53 no | 25.72 no | 17.6 no |
| goal_kicks | 17.15 | 21.98 no | 21.77 no | 20.9 yes | 18.77 yes |
| free_kicks | 29.45 | 39.67 no | 40.07 no | 41.23 no | 41.75 no |
| offsides | 4.26 | 14.02 no | 15.13 no | 15.6 no | 9.98 no |
| clearances | 29.53 | 42.32 no | 44.98 no | 45.32 no | 54.58 no |
| saves | 9.37 | 13.57 no | 14.43 no | 14.25 no | 16.72 no |
| stoppage_first_half_min | 1.49 | 10 no | 10.1 no | 9.66 no | 10.57 no |
| stoppage_second_half_min | 4.08 | 9.46 no | 8.77 no | 8.66 no | 10.35 no |

**In band: interception 5, + acceleration 5, + long ball 6, final SIM 194 4 of 22** (main at 192: 6). Own goals improve (192: 1.95 → 1.05), offsides (13.4 → 9.98), aerial duels (7.6 → 16.6), goals (10.8 → 9.2), goal kicks back in band. Worsening, with braking: fouls 27.5 → 35.2, reds out of band (0.93: all tackles from behind within 25 m outside the box, clear chance denied — the Law is right, the chances are too many), yellows 1.38 (the card model knows only the fast tackle from behind), passes 1702 → 1838, shots 39 → 48. The ground-ball rule (lateral deviation against reach plus the mate's run) changes nothing at these speeds: identical to the previous step, number for number.

## The measurement of 188 redone and of 190 (2026-11-22, DD-50/ADR-108)

Same command, three tranches 42..61, 62..81, 82..101 (60 matches), aggregated with a simple average; band = real mean ± one standard deviation (decision Y). **Correction:** the "The measurement of 188" table below marked shots (36.16, band 19.1–30.1), ground duels (147.53, band 155–210) and throw-ins (22.66, band 33.8–51.6) as "in band", which they are not: 188 was **6 of 22**, not 9 (nor 10). Remeasured here with 190's same method. No number adjusted (A5-bis).

| Metric | Real | Engine 188 | Inside? | Engine 190 | Inside? |
|---|---|---|---|---|---|
| goals | 2.68 | 10.18 | no | 10.98 | no |
| own_goals | 0.1 | 1.95 | no | 2.32 | no |
| shots | 24.6 | 36.5 | no | 37.02 | no |
| shots_on_target | 8.69 | 20.02 | no | 19.6 | no |
| penalties | 0.33 | 0.22 | yes | 0.42 | yes |
| passes | 887.68 | 1758.52 | no | 1743.95 | no |
| passes_accurate | 739.17 | 1447.9 | no | 1437.62 | no |
| aerial_duels | 38.14 | 8.97 | no | 7.9 | no |
| ground_duels | 182.63 | 147.82 | no | 146.42 | no |
| take_ons_won | 16.03 | 18.83 | yes | 18.7 | yes |
| fouls | 26 | 24.3 | yes | 24.47 | yes |
| yellow_cards | 3.97 | 6.87 | no | 7.27 | no |
| red_cards | 0.24 | 0.5 | yes | 0.67 | yes |
| corners | 10.3 | 22.12 | no | 21.5 | no |
| throw_ins | 42.72 | 22.55 | no | 23.5 | no |
| goal_kicks | 17.15 | 16.93 | yes | 17.27 | yes |
| free_kicks | 29.45 | 32.13 | yes | 32.72 | yes |
| offsides | 4.26 | 9.47 | no | 10.27 | no |
| clearances | 29.53 | 41.55 | no | 42.27 | no |
| saves | 9.37 | 13.42 | no | 13.05 | no |
| stoppage_first_half_min | 1.49 | 9.5 | no | 10.01 | no |
| stoppage_second_half_min | 4.08 | 8.78 | no | 9.13 | no |

**In band: 188 → 6 of 22; 190 → 6 of 22** (penalties, successful dribbles, fouls, reds, goal kicks, free kicks). 190 does not change any metric's band: what changes is who knows what (the reading of mates), not OI-100's root. SIM 189 (DD-49, first-time play) measured 5 of 22, and 4 of 22 with its fix: it is shelved on branch `sim-189-first-time`, it is not on main.

## The measurement of 188 (2026-11-22, DD-48/ADR-106)

`cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101` split into three tranches (42..62, 62..81, 81..101; 62 matches), engine 188, manually aggregated. The band is the same (real mean ± one standard deviation); the two non-comparable items (crosses, interceptions) stay out. No number was adjusted to fall into band (A5-bis).

| Metric | Real | Engine 188 | Band | Inside? | Cause or OI |
|---|---|---|---|---|---|
| goals | 2.68 | 10.10 | 1.0–4.3 | no | OI-100: chain of too many shots and counters |
| own goals | 0.10 | 1.97 | 0–0.4 | no | OI-100: deflected clearance under pressure |
| shots | 24.60 | 36.16 | 19.1–30.1 | yes | DD-48: header read as a shot reduces noise, but the chain stays open |
| shots on target | 8.69 | 19.87 | 5.5–11.9 | no | OI-100: too many shots on target |
| penalties | 0.33 | 0.21 | 0–0.9 | yes | — |
| passes | 887.68 | 1758.55 | 765–1011 | no | OI-100: too many passes |
| successful passes | 739.17 | 1448.81 | 614–864 | no | OI-100: too many passes overall |
| aerial duels | 38.14 | 8.84 | 25.2–51.1 | no | OI-102: known cause (ADR-081), gap open |
| ground duels | 182.63 | 147.53 | 155–210 | yes | DD-48/match context; still to read with the LUNA filter |
| successful dribbles | 16.03 | 18.95 | 10.4–21.7 | yes | — |
| fouls | 26.00 | 24.13 | 19.3–32.7 | yes | OI-114 closed |
| yellows | 3.97 | 6.90 | 2.0–5.9 | no | Declared consequence of the foul population; not tuned |
| reds | 0.24 | 0.50 | 0–0.73 | yes | — |
| corners | 10.30 | 21.92 | 6.7–13.9 | no | OI-100: chain of too many shots |
| throw-ins | 42.72 | 22.66 | 33.8–51.6 | yes | Direction improved; cause to confirm |
| goal kicks | 17.15 | 16.84 | 13.0–21.4 | yes | — |
| free kicks | 29.45 | 32.07 | 22.6–36.3 | yes | Side effect of more fouls; OI-112 untouched |
| offsides | 4.26 | 9.52 | 1.9–6.7 | no | OI-098 / OI-104: perception error not built |
| clearances | 29.53 | 41.29 | 20.9–38.2 | no | OI-100: too many clearances, ADR-064 rule |
| saves | 9.37 | 13.34 | 6.0–12.7 | no | DD-46 keeps the correct reading; stays out of band for OI-100 |
| stoppage, first half (min) | 1.49 | 9.42 | 0.1–2.8 | no | OI-101: the engine adds all time lost |
| stoppage, second half (min) | 4.08 | 8.73 | 2.5–5.7 | no | OI-101: same cause as first half |

**In band (SIM 188): 9 of 22 — wrong count, actually 6 of 22 (see "The measurement of 188 redone and of 190")** (shots, penalties, ground duels, successful dribbles, fouls, reds, throw-ins, goal kicks, free kicks). DD-48 brings in shots, ground duels and throw-ins; saves stay out by 0.64 (13.34, band 6.0–12.7). No number adjusted (A5-bis).

## The measurement of 184 (2026-11-21)

`cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101`, engine 184. The band is the same as the historical table (real mean ± one standard deviation); the two non-comparable items (crosses, interceptions) stay out.

| Metric | Real | Engine 184 | Band | Inside? | Cause or OI |
|---|---|---|---|---|---|
| goals | 2.68 | 13.20 | 1.0–4.3 | no | OI-100: chain of too many shots and counters; shot too accurate |
| own goals | 0.10 | 1.92 | 0–0.4 | no | OI-100: deflected clearance under pressure |
| shots | 24.60 | 52.70 | 19.1–30.1 | no | OI-100: too many shots |
| shots on target | 8.69 | 24.75 | 5.5–11.9 | no | OI-100: excess shots; ADR-087 already implemented on the target |
| penalties | 0.33 | 0.02 | 0–0.9 | yes | — |
| passes | 887.68 | 1526.27 | 765–1011 | no | OI-100: too many passes and too many intercepted |
| successful passes | 739.17 | 1207.85 | 614–864 | no | OI-100: too many passes overall, completion rate to be read |
| aerial duels | 38.14 | 15.77 | 25.2–51.1 | no | OI-102: known cause (ADR-081), gap still open |
| ground duels | 182.63 | 163.63 | 155–210 | yes | — |
| successful dribbles | 16.03 | 19.97 | 10.4–21.7 | yes | — |
| fouls | 26.00 | 11.37 | 19.3–32.7 | no | OI-114: too many challenges won, and a won challenge is not a foul |
| yellows | 3.97 | 4.20 | 2.0–5.9 | yes | — |
| reds | 0.24 | 0.13 | 0–0.7 | yes | — |
| corners | 10.30 | 28.87 | 6.7–13.9 | no | OI-100: chain of too many shots |
| throw-ins | 42.72 | 30.62 | 33.8–51.6 | no | OI-100: a duel rarely sends the ball out |
| goal kicks | 17.15 | 26.77 | 13.0–21.4 | no | OI-100: follow the too many clearances |
| free kicks | 29.45 | 20.35 | 22.6–36.3 | no | OI-112: probably a counting issue |
| offsides | 4.26 | 10.72 | 1.9–6.7 | no | OI-098 / OI-104: perception error not built |
| clearances | 29.53 | 73.37 | 20.9–38.2 | no | OI-100: too many clearances, ADR-064 rule |
| saves | 9.37 | 29.95 | 6.0–12.7 | no | OI-100: too many saves follow too many shots on target |
| stoppage, first half (min) | 1.49 | 8.93 | 0.1–2.8 | no | OI-101: the engine adds all time lost |
| stoppage, second half (min) | 4.08 | 8.06 | 2.5–5.7 | no | OI-101: same cause as first half |

**In band (SIM 184): 5 metrics out of 22 comparable** (penalties, ground duels, successful dribbles, yellows, reds). **Out of band: 17**, each with its cause or open OI (OI-098, OI-100, OI-101, OI-102, OI-103, OI-104, OI-112, OI-114). The drop from 6 to 5 compared with 171 is not a worsening of behaviors: DD-41 removed the last open latency term and changed reading times; the measurement is reread after every SIM without fitting numbers.

## The measurement of 186 (2026-11-22)

Same command, engine 186, same band (real mean ± one standard deviation). The two non-comparable items (crosses, interceptions) stay out. No number was adjusted to fall into band (A5-bis).

| Metric | Real | Engine 186 | Band | Inside? | Cause or OI |
|---|---|---|---|---|---|
| goals | 2.68 | 9.53 | 1.0–4.3 | no | OI-100: chain of too many shots and counters |
| own goals | 0.10 | 1.97 | 0–0.4 | no | OI-100: deflected clearance under pressure |
| shots | 24.60 | 38.07 | 19.1–30.1 | no | OI-100: too many shots (34.10 with OI-116 alone) |
| shots on target | 8.69 | 17.45 | 5.5–11.9 | no | OI-100; ADR-087 unchanged by maintainer decision |
| penalties | 0.33 | 0.30 | 0–0.9 | yes | — |
| passes | 887.68 | 1753.28 | 765–1011 | no | OI-100: too many passes; one more reading step does not reduce them |
| successful passes | 739.17 | 1444.53 | 614–864 | no | OI-100: too many passes overall |
| aerial duels | 38.14 | 9.08 | 25.2–51.1 | no | OI-102: known cause (ADR-081), gap open |
| ground duels | 182.63 | 147.38 | 155–210 | no | OI-114: more contacts won, fewer duels counted; was 163.63 at 184 |
| successful dribbles | 16.03 | 18.07 | 10.4–21.7 | yes | — |
| fouls | 26.00 | 23.93 | 19.3–32.7 | yes | OI-114 closed: derived threshold 675, 11,37 → 23,93 |
| yellows | 3.97 | 6.85 | 2.0–5.9 | no | Declared consequence of the new foul population; not tuned |
| reds | 0.24 | 0.43 | 0–0.73 | yes | — |
| corners | 10.30 | 23.40 | 6.7–13.9 | no | OI-100: chain of too many shots |
| throw-ins | 42.72 | 20.73 | 33.8–51.6 | no | OI-100: a duel rarely sends the ball out |
| goal kicks | 17.15 | 17.65 | 13.0–21.4 | yes | — |
| free kicks | 29.45 | 31.33 | 22.6–36.3 | yes | Side effect of more fouls: OI-112 was not touched |
| offsides | 4.26 | 9.33 | 1.9–6.7 | no | OI-098 / OI-104: perception error not built |
| clearances | 29.53 | 42.85 | 20.9–38.2 | no | OI-100: too many clearances, ADR-064 rule |
| saves | 9.37 | 20.80 | 6.0–12.7 | no | OI-100: too many saves follow too many shots on target; reread after DD-46 (below) |
| stoppage, first half (min) | 1.49 | 9.01 | 0.1–2.8 | no | OI-101: the engine adds all time lost |
| stoppage, second half (min) | 4.08 | 8.50 | 2.5–5.7 | no | OI-101: same cause as first half |

### The rereading of 186 (2026-11-22, DD-46)

Same engine, same 60 seeds 42..101, same band: only the saves count in `ds-reference` changes. The keeper claiming a cross emits `Save` with `claim: true`; those claims are not saves of a shot (ADR-104). On seed 42, 9 of the 21 `Save` events are claims.

| Metric | Real | Reread engine 186 | Band | Inside? |
|---|---|---|---|---|
| saves | 9.37 | 15.22 | 6.0–12.7 | no |

Saves drop 20.80 → 15.22 and return below the 17,45 shots on target: the internal impossibility is removed without touching the event, the numbers or the SIM. The metric stays **out of band** and the count stays **6/22**: the open cause is still OI-100 (too many shots on target), not the count. No number was adjusted to fall into band (A5-bis). Twin: `a_keepers_claim_is_not_a_save`.

**In band (SIM 186): 6 metrics out of 22 comparable** (penalties, successful dribbles, fouls, reds, goal kicks, free kicks). **Out of band: 16.** Compared with 184, fouls, goal kicks and free kicks enter; ground duels and yellows leave. Yellows are the declared consequence of the OI-114 threshold: the maintainer kept them out of the decision and they must not be tweaked to return to band. **`STATE.md` and decision L (16/22) are not satisfied: calibration continues.** OI-112 stays open: free kicks entered the band as an effect of more fouls, not because the advantage was fixed.

**Maintainer decision (2026-11-22):** ADR-087 stays as it is: absolute deviation under 11 m is the correct form and the residual error (54,6% against 46% on target) remains a documented OI-100 cause, not a number to tweak. Neither `error_pressure_rad` nor SIM 166's first-time shot is reopened.

**Maintainer decisions (2026-11-22), implemented together with SIM 186:** OI-116 (A): the pass is worth the best option the receiver will have where it arrives, one more step of the same thinking, no new number (DD-43/ADR-101). OI-114: go ahead with the derived threshold for the pressing foul, with the same roots as the challenge foul and StatsBomb's 6,6% source of pressures ending in a foul; yellows stay out of the decision, to be observed as a consequence and not tuned (DD-44/ADR-102). The measurement is reread without adjusting numbers (A5-bis).

**Discarded trial (2026-11-21, DD-42 not opened):** align the shot belief with ADR-087's floor — use `kick.shot_error_distance_cm(meet)` instead of `meet` in `thought::chance_with` — with a red/green twin in `ds-calculator`. On 42..101 goals drop 13.20 → 11.37 and shots on target 24.75 → 24.15, but in-band metrics stay at **5**: shots 52.45, passes 1532.10, saves 30.68, clearances 70.75. ADR-052's measurement is reserved to the maintainer (OI-100), so the trial was rolled back without a SIM bump: the under-11 m belief defect stays open, with its measurement. **Discarded trial (same date):** remove the clearance destination clamp in `technique::play_clearance`, so the out-of-play point chosen by the player stays out. Throw-ins rise only 30.62 → 30.83 (band 33.8–51.6) and clearances 73.37 → 73.80: the clamp was not the cause of the gap, and the trial was rolled back.

### The historical table (SIM 171)

**In band (SIM 171): 6 metrics out of 22 comparable** (penalties, ground duels, yellows, reds, goal kicks, second-half stoppage). **Out of band: 16**, each with its cause or open OI (OI-098, OI-100, OI-101, OI-102, OI-103, OI-104, OI-112, OI-114). History: SIM 170 **6/22**; SIM 169 **6/22**; SIM 168 **6/22**; SIM 167 **6/22**; SIM 166 **6/22**; SIM 165 **6/22**; SIM 164 **6/22**; SIM 163 **6/22**; SIM 154 **9/22**; SIM 151 **11/22**; SIM 147 **11/22**; SIM 141 **12/22**. SIM 166 (ADR-083, the loose ball rolls) does not change the count: ball physics was a prerequisite, not the cause of the behavior seen in the box. The maintainer confirms that in 2.5D the scene is identical: players make movements, but nobody gains possession with their own abilities. The drop from 12 to 6 is not a worsening of the numbers but the effect of removing puppets: more imposed order (ADR-071, SIM 154; dead balls and better feet, SIM 163), less football; the chase goes from the core outward, not the other way.

## Grade 3 parameters (phase 4.1)

The full inventory is in `L0-AUDIT.md` §7: 381 parameters, of which 25 grade 1, 0 grade 2 and 356 grade 3. None was raised to grade 1 or 2 in this phase:
- **the sources:** the ones needed are in the OIs above (StatsBomb's expected completion for passing accuracy; ground-duel outcomes for `duel.json`), and have not yet been read;
- **grade 2:** asks for a real metric held back, and the out-of-band ones are linked to each other (shots, shots on target, saves, corners, goals). Fixing one by looking at another in the same chain would not be an independent check.

So all remain in the register, with the count in `STATE.md`.

## The width of the game (2026-11-15)

- **Real, Wyscout Serie A 2017-18** (337.317 passes): 20,3% start from the outer tenth of the width, on either side.
- **Real, Metrica Sports** (sample matches 1 and 2): the ball is in the outer tenth 7,5-9,8% of the time per side; with the ball the nearest man to a touchline is 4 m away (median).
- **Engine 126** (seeds 42-51, from the tick register): 1,6% of passes start from the outer tenth; wingers did not go beyond 9 m from the line (the grid reading, fixed at 127).
- **From the center to the flank:** from tenths 2-4 of the width 7,5-17,9% of real passes arrive in the outer tenth of their own side (Wyscout); in engine 128 0,5-1,6%. From the flank instead the engine is close to real (from the outer tenth it stays there 39% against 29%). Missing is the pass to the line, and the mate holding it: with the ball in play and in the center, the real widest man is 9-10 m from the line, the engine's about 13 m (at 128; with the ball anywhere, median 10,6 m).

## Audit of historical calibrations (2026-11-19)

Requested by the maintainer: distinguish numbers chosen to explain football
from those chosen to make a count come back. Result, read on
`CHANGELOG-SIM.md`, `balance/SOURCES.md` and `context/RULES.md` A5-bis:

- **11 suspect or border-line episodes**, of which **7 still alive** in
  behavior and **4 dead or superseded**.
- The most relevant live ones: keeper reach/reaction/aim (`save.json`,
  SIM 61 and 71), foul/card thresholds (`duel.json`, `laws.json`, SIM 64),
  duel retry/slide (`duel.json`, SIM 63), `progression_gain`
  (`shot_choice.json`, SIM 57), kick speed (`kick.json`, SIM 55),
  stoppage contributions (`stoppage_time.json`, SIM 7).
- Legitimate, with source or out-of-sample verification: coach reaction,
  knock threshold, base shot error, goal→kick-off, offside threshold,
  block width, `line_break_milli` as a declared choice.
- Some documentation is old and contradicts the current value
  (`save.json`, `duel.json`, `SOURCES.md`): it should be reported, not used to
  recalibrate.

**Operational rule:** none of these numbers is a cause. If an out-of-band metric
seems to need one, prepare a DD/ADR and stop, as with
any model choice.

## Bisection of regressions (2026-11-19)

Measurement on the same 60 seeds, in separate worktrees: SIM 141 **12/22**, SIM 147
**11/22**, SIM 151 **11/22**, SIM 154 **9/22**, SIM 163 **6/22**, SIM 164
**6/22**, SIM 165 **6/22**. The first negative jump is with the off-ball
place (SIM 154, ADR-071); the second with dead balls and better feet
(SIM 163). SIM 164 adds no in-band metric: the aerial-duel cause
is removed (11.02 from 10.82), but the count stays 6/22. SIM 165 implements
the puppet amendment: the player's reading chooses the line in his own
corridor when nobody arrives, the adjacent flanks stay weighted by the game.
The ADR-070 pressure guard and the foot test stay green, and the
count stays 6/22: yellows return to band (5.00), aerial duels
go back to 10.85.

## OI-102: cause found, choice C applied (SIM 164)

The agent found the cause of aerial-duel isolation: SIM 160 sent
the second man only on the side he defends and only on a ball in flight, and
the aerial `Target` hardcodes `rank: 0`, so the second man's race in
`offball.rs` never starts. Trial B (every high ball, both sides)
brought aerial duels from 10,82 to 12,12 and goals from 5,20 to 4,52 without adding
in-band metrics, and made disappear from seeds 42-49 the shots and crosses
on which the foot test (`feet.rs`) rests.

The maintainer chose **C** (DD-19, ADR-081 `Accepted`): every high ball,
both sides, but the second man goes only if he can get there, with the run and
reading already existing, no new number. In SIM 164 `thought.rs` reads the
drop point from both sides and passes the true rank; `offball.rs` decides with the
race on the player's step. The twin
`the_second_reaches_the_near_ball_and_holds_for_the_far_one` and the foot
test `swapped_wide_men_strike_with_the_feet_they_have` are green. The measurement
on the same 60 matches 42..101 (2026-11-20) gives the table's numbers
above: aerial duels rise from 10.82 to 11.02, goals from 5.20 to 5.25, and the
in-band metrics stay 6 of 22. OI-102's cause is closed; the count
gap remains and must be sought in another core cause. In SIM 165
ADR-071's amendment (off-ball place read by the player, not imposed)
makes the ADR-070 pressure twin green again without touching seeds or assertions,
and the count stays 6/22: the two causes are coupled in golden 165. In SIM 166 ADR-083 gives rolling back to the loose ball without new numbers; golden and count stay 6/22, and the maintainer in 2.5D sees the same scene: the defect is not that the ball is still, but that gaining possession is not yet a player's action with his abilities.

## The away side's advantage (2026-11-30, SIM 250, bug hunt open)

Found by the season instrument (`plans/L1.md`, "Season realism"): the away side wins half the season's matches. The engine's, not the season's: in 200 friendlies (seeds 42..241, `examples/home_away_probe.rs`) the away side wins 104 against 59 (37 draws) and scores 382 goals against 256. With no home advantage in the model, and squads drawn alike, the sides should be level. Read-only so far:

- **By side, 40 friendlies** (`examples/side_split_probe.rs`, the `compare` counting rules): possession home 53,8%; shots home 12,05 / away 15,82; on target 3,92 / 7,15; corners 2,33 / 4,45; passes, duels, fouls, cards, offsides about level.
- **The shots themselves are alike** (`examples/side_shots_probe.rs`): mean distance 15,5 / 15,1 m and the same on-target share by distance band (under 11 m 79,3% / 79,5%; 11-16,5 m 63,7% / 61,1%; 16,5-25 m 42,2% / 46,2%). The away side shoots 31% more often, not better.
- **Where the ball is** (`examples/side_zones_probe.rs`, 20 friendlies): both sides keep about 62% of their possession in their own third, but the away side reaches its attacking third 13,6% of its ticks on the ball against 9,7%; the defending last man stands 32,1 m (home) / 33,8 m (away) from its own goal.
- **A mirror test of the carrier's choice** (`read.rs` `build_choice`, a scene and its 180° rotation, ids of either side, not kept): the ten candidates and their worths are identical to the sixth decimal. The asymmetry is not in the reading of the choice: it is upstream (the scene the engine builds for each side) or downstream (the execution, the off-ball movement), in `ds-match`.
- **Read and found symmetric:** `resolve_shot` (the miss in the shooter's own frame), `check_shot_crossing`, `out_of_play`, `goal_cone`, `scene_lines`/`lines`, `natural_foot_at`, `move_agents`' snapshot, `ds-matchday::build`.

- **Found and fixed (in the tree, not yet a SIM):** `shape::place` read a place's width ("0 on the left") on the absolute y for both sides, so the home side (attacking +x, its left is the high y) stood mirrored, its left men on its right, while every reading of the foot and the side (`natural_foot_at`, the shot's miss) works in each side's own frame. A mirror match (`examples/mirror_probe.rs`: the same men with the sides swapped and the toss turned) parted at tick 0 by 37 m; with the width read in the side's own frame it is exact at tick 0. Twin `each_side_stands_in_its_own_frame`.
- **Not the whole cause:** after the fix, 60 friendlies give the away side 33 wins against 16 (goals 104 / 82); with the away side kicking off 37 / 12; with the psychology off 29 / 19. **Two identical sides** (`examples/clone_probe.rs`, each away place keyed to the home man) still give the away side 23 against 13 (goals 80 / 52): the bias is the engine's. Turning the order in which the two sides choose off the ball changes nothing (the same result to the goal). The carrier's choice is mirror-exact; the slot enters only as a tie-break.
- **Where the rest is (after the fix, 40 friendlies):** shots 12,28 / 14,72, on target 4,35 / 6,45, corners **2,23 / 4,53**. The corners say where: of the corners the away side wins, 66 in 30 matches come right after its own `Pressure` (a man entering the home carrier's radius) against 17 the other way (`examples/corner_origin_probe.rs`); the sequences are the home side's build-up from the back under pressure, defenders and keeper passing near their own goal line, and the ball going out over it with no other act told. Next: the back pass and the ball near the home goal line, by side.
- **Also seen (a bug, the other way):** `referee.rs` and `ball.rs` tell the side of the last touch by `ctx.match_.home.players`, the starting eleven of the input: a home substitute's touch is read as the away side's. To fix with `team_of`.
**Next:** the advance from the middle to the attacking third, by side (the carrier's and the passer's choices; the block's shift), then a mirrored match (the same identities on the two sides, keyed) to find the first decision that differs. Nothing tuned (A5-bis).

## The measurement of 249

ADR-126 (DD-125): the ground tackle won strikes the ball instead of handing it to the winner. Measured on 42..101 against the flattened bundle, two columns (DD-123): **16 of 20 comparable covered with the envelope** (as 248), **12 of 20 with Mid/Normal alone** (13 at 248: `corners` 6,92 → 6,62 falls under the union's 6,73 and is not tuned, A5-bis). What moved: `clearances` 16,88 → 21,70 (now inside one source's interval, cop 1/2, still uncovered for the envelope rule), `throw_ins` 20,47 → 22,42, `passes` 1087,00 → 1014,00 and `passes_accurate` 987,65 → 920,27 (both nearer the union), `goals` 3,63 → 3,53, `aerial_duels` 5,32 → 4,83, `ground_duels` 186,23 → 186,47. Uncovered: `aerial_duels`, `ground_duels`, `throw_ins`, `clearances`. The throw-ins move little, as the reading of order 9 foresaw: the larger cause is where the play lives (DD?-G), not the contact. Golden L0/L1 and seeds regenerated (cup 58, level 45, kicks 58, header 42, decided 42).

## `throw_ins` 20,47 against 42,75: where the ball goes out (2026-11-30, SIM 248, operator order 9)

Read-only, no model change. Real side: the raw Wyscout soccer-logs Serie A 2017-18 (380 matches, CC BY 4.0), `tools/ds-reference/probes/wyscout_touchline.py`; engine side: SIM 248, seeds 42..61, `examples/throw_in_origin_probe.rs`, `duel_touchline_probe.rs`, `ball_lane_probe.rs`. The count is not the gap: the raw gives 42,72 throw-ins a match (the band's 42,75) and every engine exit over the touchline has its `ThrowIn` (`referee.rs:158-206`).

**The act before the throw-in, per match (real / engine):** passes of every kind 10,25 / 10,95; clearances 9,33 / 7,25; **ground and aerial duels 13,39 / ~0,10**; **`Touch` (deflections, failed controls) 8,41 / 0**. Passes and clearances are already real; the missing ~21 a match are the contact and the touch.

**Two causes on the pitch, both measured:**
1. **The play lives away from the touchline.** On-ball open-play events within 5 m of a touchline: real 13,66%, engine (ticks with a carrier) 3,39%; within 10 m: 30,53% against 10,65%. Ground duels within 10 m: real 37,5% of the rows, engine 7,9%. The wide man is there (with the ball, the side's man nearest a touchline: engine median 5,6 m, Metrica 4 m, §"The width of the game"): what is missing is the ball going to him and staying on the flank — the same finding of 15/11 ("missing is the pass to the line"), still true at 248.
2. **The contact never sends the ball out.** After an engine ground duel the next act is a throw-in 0,05% of the time (0,10 a match; of 57,6 loose balls a match, none); the real rate is 10,1% of the rows within 5 m of the line, 4,8% at 5-10 m, 1,2% at 10-20 m, 0,3% beyond. The engine's tackle won gives the defender the ball at his feet in the same tick (`duels.rs` `challenge_carrier`: `winner == challenger` → `set_carrier`), the declared distance of ADR-042 ("no body control, maximal force, posture or point of impact yet"); the loose ball always runs away from the defender at 5 m/s (`loose_from_contact`, Metrica median). With the engine's own duel positions and the real exit rates (per contest, twice the per-row rate) the contact alone would give about 3,6 throw-ins a match; with the real positions too, about 6,6.

**The pass to the flank (same day, cause 1 read further).** Completed passes from tenth k of the width (folded on the nearer touchline) that reach the outer tenth of their side, real (raw Wyscout, accurate passes) / engine (record, seeds 42..61, `examples/flank_pass_probe.rs`): from tenth 1 27,85% / 27,94% (on the flank it stays as in a real match), from tenth 2 24,10% / 10,39%, tenth 3 18,42% / 6,19%, tenth 4 11,55% / 3,43%, tenth 5 7,33% / 1,37%. A twin read inside `read.rs` (two mates equally free and equally far, one inside, one on the flank, not kept) gives the flank pass the lower worth at every depth (70 m: 2,05 against 2,57; 85 m: 2,35 against 6,54 without the receiver's next pass, 4,38 with it), and the term that makes the gap is the chance of a shot from the spot inside `space_value` (`behaviour.rs`, ADR-052 §3, `chance / possession_value` with `possession_value` 0,02): from 35 m centrally it is worth about 2 possessions, on the flank at the same depth about 0,06. The value of a space is what a shot from there gives; a flank spot is worth only what one pass later gives. Whether that definition is right is a doctrine question (DD?-G in `STATE.md`), not a number to move.
After a ground defending duel won (raw Wyscout, 30,7 a match) the next man on the ball is a mate of the winner 53,09%, the winner 37,38%, an opponent 9,19%, a throw-in 0,21%: the engine gives the winner the ball every time (ADR-126, DD-125).

**What is not a cause:** the shape's width (`block.json`, 47,3 m with the ball, measured) and the count. **Next:** (1) why the ball does not go to the wide man — the pass value toward the flank against the inside, a choice question, read in `read.rs` with a twin, never a weight; (2) the contact that knocks the ball away is a doctrine question (DD?-F in `STATE.md`). Nothing is tuned (A5-bis).

## The measurement of 251

Each side stands in its own frame (`shape::place`): the home side no longer plays mirrored, its left men on its right touchline. Measured on 42..101 against the flattened bundle, two columns (DD-123): **16 of 20 comparable covered with the envelope** (as 249), **12 of 20 with Mid/Normal alone** (as 249). What moved: `goals` 3,53 -> 3,10 (nearer the union's 2,68), `own_goals` 0,32 -> 0,17, `red_cards` 0,37 -> 0,23, `corners` 6,62 -> 6,22, `goal_kicks` 14,43 -> 13,32, `passes_accurate` 920,27 -> 935,23 (cop 1/2 -> 0/2), `take_ons_won` cop 0/2 -> 1/2. Uncovered as before: `aerial_duels`, `ground_duels`, `throw_ins`, `clearances`. Nothing tuned (A5-bis). The side split on 40 friendlies (seeds 42..81, `side_split_probe`): goals home 1,35 against away 1,70, corners 2,23 against 4,53, shots on target 4,35 against 6,45 — the away side's advantage is smaller but not gone; the corners say where to read next (the home build-up under pressure near its own goal line, `corner_origin_probe`). Not a bug after reading: `ctx.match_` is the live squad (`simulate.rs`, `on_live`), so a home substitute is read as home. Golden L0/L1 and seeds regenerated (cup 52, level 52, kicks 52, header 59, decided 42).

## The measurement of 252

The offer's ties read in no frame (`TeamView::act_target`): the home back four no longer offers on its own goal line when its keeper has the ball. Measured on 42..101 against the flattened bundle, two columns (DD-123): **16 of 20 comparable covered with the envelope** (as 251), **13 of 20 with Mid/Normal alone** (12 at 251): `corners` 6,22 -> 8,07 (cop 0/2 -> 2/2, now inside both sources). What else moved: `goals` 3,10 -> 3,23, `penalties` 0,23 -> 0,08, `own_goals` 0,17 -> 0,35, `clearances` 20,97 -> 19,67 (cop 1/2 -> 0/2), `throw_ins` 22,47 -> 21,12, `crosses` 5,47 -> 6,93. Uncovered as before: `aerial_duels`, `ground_duels`, `throw_ins`, `clearances`. Nothing tuned (A5-bis). The engine's home/away asymmetry is closed: two identical squads, seeds 42..81, home wins 14 against away 14 (12 draws), goals 67 against 66 (at 251: 13 against 23, 52 against 80); with the real fixtures corners 4,00 against 4,08 (`side_split_probe`, `target/side-split-252.txt`). Golden L0/L1 and seeds regenerated (cup 49, level 49, kicks 49, header 43, decided 42).

## The measurement of 253

The corridors are read from his left as he attacks (`offball::corridors_from_his_left`) and a pass to a man no longer on the pitch goes ahead in the passer's direction: the repo audit's B1 and B2, the same family as 251/252. Measured on 42..101 against the flattened bundle, two columns (DD-123): **16 of 20 comparable covered with the envelope**, **13 of 20 with Mid/Normal** (both as 252). What moved: `goals` 3,23 -> 2,93 (the union's 2,68), `penalties` 0,08 -> 0,03 (still inside the union, 2/2), `aerial_duels` 3,88 -> 4,40, `clearances` 19,67 -> 20,03, `throw_ins` 21,12 -> 21,70, `crosses` 6,93 -> 6,60, `interceptions` 70,88 -> 74,10. Uncovered as before: `aerial_duels`, `ground_duels`, `throw_ins`, `clearances`. Nothing tuned (A5-bis). Golden L0/L1 and seeds regenerated (cup 44, level 44, kicks 44, header 42, decided 42).

## DD-128: every metric measured with the source's definition (2026-12-01, SIM 253, no model change)

The maintainer's closure (24 of 24, `context/STATE.md`) asks the four "not comparable" to be made comparable by measuring the engine with the source's own definition, fixed before measuring. Done in `tools/ds-reference` only, the engine untouched:
- **crosses**: open-play on both sides; the engine's pass with the `cross` qualifier is not counted when it is the kick of a restart (corner, free kick, throw-in, goal kick, kick-off).
- **interceptions**: both count each opponent's pass read and cut once, whatever touch cuts it (Wyscout tag 1401; the engine's `Interception`, told before the cutter's choice): the same act, now comparable.
- **stoppage**: both from the last recorded act of the half (pass, shot, duel, foul, restart...), not the whistle, as Wyscout's log ends a half.
- **openplay's definitions** read literally: its aerials count both contestants, translated ×0.5 by definition in the manifest (`units`, DD?-A); its ground duels are attempted tackles (its own word: PROXY), its crosses include set pieces, its interceptions are narrower than Wyscout's: for those three it is no longer a truth source (`truth_notes` in `bundle.json`).
- **per player** (DD?-C): a duel is credited to both contestants where the event names the second man; the match keeps one per contest.

Guards: `the_corner_kick_is_not_an_open_play_cross`, `the_half_ends_at_its_last_recorded_act`, `openplay_aerials_are_halved_by_their_definition`, `every_metric_is_measured_with_the_source_s_definition`, and the per-player partition test (red before by construction: the corner cross counted 1, the half 2,5 minutes).

**Measured on 42..101, SIM 253: all 24 comparable; 20 of 24 covered with the envelope, 16 of 24 with Mid/Normal.** Newly covered: `ground_duels` (183,30 against Wyscout 182,63 ± 27,54), `interceptions` (74,10, envelope 68,08–88,13 against 75,89–103,83), the two stoppage times (1,87 and 4,42 against 1,49 ± 1,35 and 4,08 ± 1,61). Uncovered: `crosses` (4,25 open-play against 33,83: the play does not go wide, DD?-G), `aerial_duels` (4,40 against Wyscout 38,14 ± 12,98 and openplay halved 25,95 ± 8,68), `throw_ins` (21,70), `clearances` (20,03). Nothing tuned (A5-bis).

Where the aerial duels come from in real football (raw Wyscout Serie A 2017-18, `probes/wyscout_aerials.py`): after a goal kick the next act is an air duel 60% of the time, a corner 52%, a launch 45%, a free-kick cross 44%, an open-play cross 17%, a high pass 16%.

## The aerial duels: few high balls, and the set piece played safe (2026-12-01, SIM 253, read-only)

**Not the second man.** `examples/lofted_ball_probe.rs` (seeds 42..51): the engine plays about **21 balls a match above head height**; real football about 157 (raw Wyscout: high passes 71,6, crosses 33,8, launches 21,2, goal kicks 17,2, corners 10,3, free-kick crosses 3,6). When the engine's ball is high, it ends in an aerial duel as often as a real high pass (12% against 16%): when the ball is in the air the second man is there. The duels are missing because the balls are.

**The set pieces are played safe.** `examples/restart_kick_probe.rs` (seeds 42..61): after a **corner** the kick is a cross 17% of the time, it reaches a mate 89%, it is followed by an aerial duel 0% (real: an air duel follows 52%, and a corner is a delivery into the box almost always); after a **goal kick** an aerial duel 0% (real 60%), the keeper plays short or to a free mate. The taker weighs a contested delivery (`read.rs`, the lofted branch: `aerial_share`, the landing's `space_value`) against a sure pass whose receiver's next pass is read (OI-116 lookahead), and the sure pass wins.

**The common cause is DD?-G.** A space is worth the chance of a shot from it (ADR-052 §3): the box landing of a cross is worth the header, never the second ball or the shot that follows the knock-down; a flank spot is worth almost nothing. Option (b), "the best of its own shot and of what it offers next", needs **the chance that a ball delivered from a spot becomes a shot**: the engine has no scene-free measure of it (`distance_plausible` is 1 on almost the whole passing range, so using it would make every spot of the attacking half worth the penalty spot's shot). Option (a), "is the inside receiver freer than in a real match", needs tracking data (the Metrica sample games, read remotely on 30/11, not on this machine). Neither is guessed: nothing changed in the engine (A5-bis). **Next:** (1) fetch the Metrica sample tracking and measure the inside receiver's room against the engine's; (2) measure from raw Wyscout, per zone of delivery, the share of crosses and corners followed by a shot within a few seconds, as the declared source of "what a delivery offers next"; (3) then (b) with a twin and an amendment to ADR-052 §3.

## What a delivery offers next: the source for DD?-G (b) (2026-12-01, read-only)

Step (2) of the aerial findings above, done: `probes/wyscout_deliveries.py` on the raw Wyscout Serie A 2017-18 (380 matches), every pass by its kind and the zone it is played from (depth band; flank = the outer fifth on either side), and the share followed by a shot of the same side before the other side acts. The window is not chosen: 5, 10 and 15 seconds side by side.

| Delivery | Per match | Shot within 5 / 10 / 15 s |
|---|---|---|
| open-play cross, last 17%, flank | 16,38 | 10,0% / 10,7% / 11,0% |
| open-play cross, final third, flank | 8,65 | 10,6% / 11,4% / 11,7% |
| open-play cross, last 17%, inside | 6,20 | 12,9% / 13,4% / 13,5% |
| corner | 10,30 | 17,0% / 20,2% / 20,8% |
| free-kick cross, final third, flank | 1,44 | 16,4% / 17,5% / 17,5% |
| high pass, final third, inside | 4,52 | 7,6% / 11,0% / 11,8% |
| other pass, final third, flank | 62,89 | 3,1% / 6,5% / 8,1% |
| other pass, final third, inside | 71,22 | 9,1% / 13,5% / 15,1% |
| other pass, last 17%, inside | 8,83 | 29,7% / 31,6% / 32,3% |
| other pass, middle third, inside | 118,15 | 1,5% / 4,5% / 6,4% |

What it says: a cross's answer is settled in five seconds (the share barely moves with the window), and it is about one in nine, a corner one in five. A ball crossed from the flank offers a shot about as often as a short pass inside the final third, and three times as often as a pass along the flank. In real football the flank is worth its delivery; in the engine a flank spot is worth only the shot from it (ADR-052 §3), almost nothing. This is the declared source option (b) needed; the window-free shares (crosses, set-piece deliveries) are the ones to read, the ground passes' shares depend on the window and are not a source. **Next:** (b) itself, with an amendment to ADR-052 §3 and a twin: a spot's value is the best of its own shot and of what its delivery offers next, the latter read from the actor's own scene, checked against this table (not tuned to it: A5-bis). Option (a) (the inside receiver's room, tracking data) stays open.

## The measurement of 254

A header at goal is made hard by the opponents' pressure on the header, read like a kick's (`technique::header_pressure`, from `thought::kick_pressure_on` over the other side only); before, a binary "contested" counted any second man, a team-mate too (hidden-dice audit, night queue 2026-12-01). Twin: `a_mate_beside_him_is_no_pressure_on_his_header`. Measured on 42..101 against the flattened bundle with DD-128's definitions: **20 of 24 covered with the envelope** (as 253), **17 of 24 with Mid/Normal** (16 before). What moved: `goals` 2,93 -> 1,95 (union 2,68 ± 1,65, still inside), `penalties` 0,03 -> 0,15, `shots_on_target` 7,68, `crosses` 4,25 -> 4,05, `aerial_duels` 4,40 -> 4,92, `ground_duels` 183,30 -> 184,83, `throw_ins` 21,70 -> 20,83, `clearances` 20,03 -> 20,77, `interceptions` 74,10 -> 74,70. Uncovered as before: `crosses`, `aerial_duels`, `throw_ins`, `clearances` (DD?-G). Nothing tuned (A5-bis). Golden L0/L1 and seeds regenerated (cup 52, level 43, kicks 52, header 43).

## The measurement of 255

An aerial duel needs a contender of the other side (before, two team-mates who both reached the ball made one, and `against` could be the winner's own team-mate), and an exact tie in the air goes to the man nearer the ball (`AerialContender::distance_sq`; before, the first listed, home first). Hidden-dice audit, night queue 2026-12-01. Guards: `an_aerial_duel_is_between_the_two_sides`, `between_two_equals_in_the_air_the_nearer_wins`. Measured on 42..101 with DD-128's definitions: **20 of 24 covered with the envelope, 17 of 24 with Mid/Normal** (as 254). Only one row moves: `aerial_duels` 4,92 -> 3,67: a quarter of what the engine counted as air duels were two team-mates under the same ball. Every other metric is identical to 254 to the hundredth: no exact tie in the air decided a ball on these seeds. The gap to the real air duels (Wyscout 38,14 ± 12,98) is therefore wider than it looked, and still DD?-G's (few high balls, set pieces played safe). Nothing tuned (A5-bis). Golden L0 regenerated; seeds and the season golden unchanged.

## The keeper he imagines: where keepers stand at the shot (2026-12-01, DD-130, SIM 256)

Decomposing a cross's worth for DD?-G (b), in a temporary twin inside `read.rs` (not kept): a passer on the flank at 88 m, a striker at (98 m, 1 m off the centre line) and a mate at 22 m inside. The striker's space was worth **1,93**, the mate's 22 m out **8,05**. A sweep of `space_value` along the goal's centre line: 3 m 1,97, 5 m 1,95, 7 m 1,93, then 9 m **22,48**, 11 m 23,02, 16 m 16,74, 25 m 6,96. Inside 8 m the chance of the space was exactly zero. The cause is `read.rs::keeper_off`, the keeper imagined for a space not seen yet: declared at 2 m off his line, up to 6 m as the ball came near (`(1 − d/30 m) × 4 m + 2 m`), so at 7 m he met the shot 1,9 m from the shooter and at 3 m behind him, and `chance_with` saw no goal left to aim at.

The source, read before anything was chosen: `probes/statsbomb_keeper_depth.py` on StatsBomb open data, Serie A 2015/16, the first 100 matches by id (StatsBomb Public Data User Agreement, with attribution; downloaded outside the repo), every open-play shot with one keeper in its freeze frame (2.476 shots), the keeper's depth along the line from the goal centre to the shooter:

| Shooter's distance | Shots | Keeper along the line, median | Goals | StatsBomb xG |
|---|---|---|---|---|
| 0-4 m | 20 | 1,21 m | 70,0% | 0,625 |
| 4-6 m | 67 | 1,42 m | 38,8% | 0,368 |
| 6-8 m | 132 | 1,46 m | 23,5% | 0,193 |
| 8-10 m | 200 | 1,98 m | 14,5% | 0,138 |
| 10-12 m | 197 | 2,19 m | 14,2% | 0,128 |
| 12-14 m | 180 | 3,24 m | 11,7% | 0,116 |
| 14-17 m | 292 | 3,33 m | 8,6% | 0,086 |
| 17-20 m | 284 | 3,14 m | 5,3% | 0,059 |
| 20-25 m | 556 | 2,83 m | 3,6% | 0,035 |
| 25-30 m | 379 | 2,37 m | 1,8% | 0,021 |
| 30-40 m | 169 | 2,09 m | 0,6% | 0,010 |

The real keeper never stands 5-6 m out at a shot; near the goal he stays near his line, and the chance of a shot rises as the distance falls. The medians are now `thought.json` `keeper_off_cm` (each at its band's middle, straight between them, flat beyond the ends). The goals and xG columns are context only: the engine's chance is still computed from its own kick and save, never fitted to them (A5-bis). After: the six-yard box is worth more than the edge of the area (twin `the_six_yard_box_is_worth_more_than_the_edge_of_the_area`).

## The measurement of 256

The keeper imagined for a space not seen yet stands where keepers stand at a shot (DD-130, the section above). Measured on 42..101 against the flattened bundle with DD-128's definitions: **20 of 24 covered with the envelope** (as 255); with the Mid/Normal value inside the union's interval, 19 of 24 (out: `passes_accurate`, `crosses`, `aerial_duels`, `throw_ins`, `saves`). What moved from 255: `goals` 1,95 -> 1,77 (union 2,68 ± 1,65, inside), `shots_on_target` 7,68 -> 6,28, `penalties` 0,15 -> 0,22, `crosses` 4,05 -> 4,08, `aerial_duels` 3,67 -> 3,30, `ground_duels` 184,83 -> 178,18, `throw_ins` 20,83 -> 22,07, `clearances` 20,77 -> 22,38 (Mid/Normal now inside the union, the envelope still short of the rule's two sources), `interceptions` 74,70 -> 77,78. Uncovered as before: `crosses`, `aerial_duels`, `throw_ins`, `clearances`. The six-yard box now has its worth, yet the crosses do not move: what keeps the play off the flank is not the landing's value alone, and fewer shots reach the target (the spaces near the goal now draw shots a keeper in view still saves). Read, not tuned (A5-bis). Golden L0/L1, the season golden and the seeds regenerated (cup 46, level 46, kicks 46, header 46, decided 42).

## The measurement of 257

A place without the ball is worth the ball he can give from it (ADR-130, DD-131, DD?-G option (b)). Measured on 42..101 with DD-128's definitions: **20 of 24 covered with the envelope** (as 256). What moved from 256: `goals` 1,77 -> 1,95, `aerial_duels` 3,30 -> 3,72, `crosses` 4,08 -> 3,88, `clearances` 22,38 -> 20,77, `interceptions` 77,78 -> 75,48, `ground_duels` 178,18 -> 174,40. The flank pass (`flank_pass_probe`, seeds 42..61) does not move: from the second tenth 12,21% at 256, 10,90% at 257 (real 24,10%). Option (b) on the place is right by ADR-101's reading and changes almost nothing: the flank is not lost where the man without the ball stands. Read, not tuned (A5-bis).

## The four uncovered as effects: what enters the decision (2026-12-01, read-only, SIM 257)

The maintainer's order (2026-12-01): treat `crosses`, `aerial_duels`, `throw_ins` and `clearances` as effects and go back to the causes through everything that enters the player's decision, with LUNA and partita vera. A temporary trace (not kept) printed every on-ball decision of 20 matches (seeds 42..61, 43.816 decisions): the scene, every candidate's worth and whether the read filter hid it, the chosen act, and for each lofted candidate its terms (sure, gain, loss, contested, offside).

What the man with the ball chooses, by zone (open play; P pass, L loft, T through, C carry, H hold, S shot):

| Zone | Decisions | P | L | T | C | H | S | best loft would top if seen |
|---|---|---|---|---|---|---|---|---|
| final third, flank | 426 | 56,1% | 3,8% | 2,3% | 14,3% | 6,1% | 1,6% | 5,4% |
| final third, inside | 2.853 | 34,1% | 2,3% | 3,5% | 33,3% | 1,0% | 9,7% | 2,5% |
| middle third, flank | 2.127 | 48,5% | 1,6% | 3,3% | 41,4% | 1,6% | 0 | 3,7% |
| middle third, inside | 6.803 | 59,9% | 3,3% | 5,2% | 25,3% | 1,5% | 0 | 4,9% |
| own third, flank | 6.149 | 35,3% | 1,3% | 1,8% | 59,4% | 0,5% | 0 | 2,6% |
| own third, inside | 23.936 | 46,7% | 1,7% | 1,5% | 47,4% | 0,8% | 0 | 5,7% |

The best loft he did not play, its terms (medians) against the act he chose:

| Zone | sure | gain at landing | loss | contested | its worth | chosen worth |
|---|---|---|---|---|---|---|
| final third, flank | 0,36 | 5,45 | 1,77 | 53% | 1,43 | 5,92 |
| middle third, inside | 0,71 | 1,81 | 2,27 | 30% | 0,98 | 2,38 |
| own third, inside | 1,00 | 1,27 | 2,32 | 24% | 1,15 | 1,52 |

What it says, one cause at a time:

1. **The read filter hides the loft from about half the men** (`choice.rs`, the options "few would see": a loft's visibility is the man's creativity, hidden below 1 − game reading). Where creativity < 1 − reading every loft is hidden (17.585 decisions), at equality 61%, above it none. With LUNA the finger is the label "loft"; the moon of a cross from the flank or a long ball from the back is an option every player sees in a real match. But it is not the main cause: seen, the best loft would top the choice only 2,5-5,7% of the time.
2. **The main cause is the value: the same mate is worth more on the ground than in the air.** In his own third the best loft is sure (1,00: the mate arrives first) and is worth its landing's space, 1,27; the ground pass he plays instead is worth 1,52, because it is worth the receiver's next pass too (ADR-101, OI-116) and the loft is not (ADR-101 §Consequences, DD-76, SIM 213). The moon is the same, the mate with the ball where it arrives; the finger, ground or air, changes how much of his future the passer reads. On the flank in the final third the cross (worth 1,43) loses to a ground pass worth 5,92 for the same reason.
3. **The clearance is offered and never chosen.** In his own third under pressure a clearance is offered in 41,8% of the decisions and chosen in 0,2% (median worth −2,22 against 1,32 for the act chosen, a pass 78%, a carry 11%). It is read like the loft: the landing's bare space, no next ball; and into touch it is worth `expected(0, 0, loss)`, the loss of the opponents' ball at the touchline, with nothing for the stop and the shape he recovers.
4. **No missed ball goes out.** `missed_at` and `lofted_missed_at` place a missed ball where it was cut or came down, or in his own goal; neither sees the touchlines or the goal lines. In a real match a long ball missed often goes out (a throw-in, a goal kick), which costs less than the ball lost in play; in the thought it costs the same. SIM 213 removed the loft's lookahead because the corners rose with it (SIM 210: corners 7,23 -> 18,97, with crosses 7,8 -> 14,2, aerial duels 6,6 -> 11,0, throw-ins 19,1 -> 33,4 all towards the real), and named this as the reason: the ball can leave the pitch before the receiver plays.
5. **A side finding: the carry.** In his own third a man carries the ball 47-59% of the time; in a real match defenders pass or clear. To be read separately.

**The chain, effects to cause:** few lofts (21 high balls a match against 157) -> few crosses, few air duels, few defensive headers (clearances), few balls going out (throw-ins). The lofts are few because a ball in the air is read without the next play a ball on the ground is read with, and half the men do not see it. Nothing changed (A5-bis). **What would follow** (a decision of the doctrine, ADR-101's §Consequences and DD-76): the same reading for the same mate on the ground and in the air (and for the clearance's landing), together with a missed ball that goes out where its line leaves the pitch (the restart the Laws give), so that SIM 213's objection is answered rather than ignored; and the loft out of the "few would see" filter where it is a cross or a long ball.

## The measurement of 258

A missed long ball may go out (DD-132), the first step of the causes above. Measured on 42..101 with DD-128's definitions: **20 of 24 covered with the envelope** (as 257). The four move a little, all towards the real: `throw_ins` 21,33 -> 22,17, `aerial_duels` 3,72 -> 3,98, `crosses` 3,88 -> 3,95, `clearances` 20,77 -> 21,37; `goals` 1,95 -> 1,90, `shots_on_target` 6,17 -> 6,63. Alone, this step only makes a risky ball a little cheaper; it is the condition of the next (the controlled loft read with the mate's next pass, SIM 259). Read, not tuned (A5-bis).

## The measurement of 259

The long ball he controls is worth his next pass (DD-133, ADR-101 amendment), the second step of the causes above. Measured on 42..101 with DD-128's definitions: **21 of 24 covered with the envelope** (20 at 258); with the Mid/Normal value inside the union's interval, 20 of 24 (out: `passes_accurate` 926,50 just above 925,07, `crosses`, `aerial_duels`, `throw_ins`). Newly covered: `throw_ins` 22,17 -> 28,87 (envelope 28,42-37,60). What else moved from 258: `shots` 23,10 -> 25,72 (real 25,32), `shots_on_target` 6,63 -> 8,97 (real 8,68), `corners` 8,10 -> 12,80 (real 10,32, inside), `saves` 3,58 -> 3,98, `goal_kicks` 15,23 -> 16,57, `offsides` 6,42 -> 5,30, `aerial_duels` 3,98 -> 4,32, `crosses` 3,95 -> 4,25; `clearances` 21,37 -> 21,52; `goals` 1,90 -> 1,93. SIM 210's corners do not come back (18,97 then): SIM 258 answered their cause. `lofted_ball_probe` (seeds 42..51): 33,7 balls above head height a match (21 at 253, real 157), but only 4% end in an air duel (real 16%): 88% come down with no opponent within 3 m. The long ball now goes where nobody of theirs gets in time; in a real match those landings are rarer, the defending block being tighter: the receiver's room, option (a), the tracking data. Read, not tuned (A5-bis).

## Where the play lives: every metric as an effect (2026-12-01, read-only, SIM 259)

The maintainer's order (2026-12-01): analyse every metric as the four uncovered ones were, as effects of what the players decide. The first reading is where the acts are and what they are, zone by zone, on both sides with the same zones (thirds of the length from the acting side's own goal; flank the outer fifth of the width) and the same kinds, counted as acts done: real, `probes/wyscout_choice_by_zone.py` on the raw Wyscout Serie A 2017-18 (380 matches); engine, `examples/choice_zone_probe.rs` (seeds 42..61, SIM 259). Carries are left out on both sides (Wyscout writes only some), and so are the restarts' kicks.

| Zone | acts a match, engine / real | engine P / L / X / T / S / K | real P / L / X / T / S / K |
|---|---|---|---|
| own third, inside | **554** / 194 | 92,1 / 2,4 / 0,1 / 1,9 / 0 / 3,6 | 71,8 / 16,2 / 0 / 0,1 / 0 / 12,0 |
| own third, flank | 109 / 87 | 94,4 / 3,2 / 0,7 / 2,3 / 0 / 0 | 76,7 / 18,2 / 0 / 0,2 / 0 / 4,9 |
| middle third, inside | 165 / 267 | 88,7 / 3,8 / 0,2 / 6,8 / 0 / 0,7 | 89,7 / 8,8 / 0,1 / 1,3 / 0,1 / 0,2 |
| middle third, flank | **37** / 162 | 87,8 / 8,3 / 3,0 / 3,8 / 0 / 0,1 | 88,5 / 9,5 / 0,2 / 1,2 / 0 / 0,7 |
| final third, inside | 63 / 116 | 59,5 / 4,6 / 0,2 / 3,9 / 32,0 / 0 | 63,6 / 11,3 / 7,2 / 5,5 / 19,6 / 0 |
| final third, flank | **8** / 107 | 77,7 / 21,1 / 18,1 / 0 / 1,2 / 0 | 70,9 / 25,9 / 23,5 / 2,7 / 0,2 / 0,2 |

(L includes X.) The totals agree (about 935 acts a match on both sides); where they are does not: the engine plays 71% of its acts in its own third (real 30%) and 1% on the flank of the final third (real 11%). Where the engine gets there, it chooses much as a real player does: on the flank of the final third it crosses 18% of the time (real 23,5%). **The crosses are few because the ball does not get there**, not because the man there will not cross; the clearances are few because the defenders are seldom attacked; the accurate passes are many (926 against 770) because most are quiet passes among the defenders.

Why the ball does not get there: where the passes go, forward / back by more than 5 m along the length, and how many are complete:

| Zone | engine fwd / back | real fwd / back | engine complete fwd | real complete fwd |
|---|---|---|---|---|
| own third, inside | 32,3% / 28,8% | 64,0% / 11,6% | 97,7% | 81,8% |
| middle third, inside | 30,9% / 50,4% | 52,8% / 21,9% | 92,7% | 83,4% |
| final third, inside | 21,2% / 61,9% | 40,3% / 22,4% | 89,0% | 69,9% |

The engine's man passes back two to four times as often as a real one, forward half as often, and when he passes forward it almost always arrives: he plays it only when he is nearly sure. A temporary trace (not kept; seeds 42..51) of every ground-pass option and its terms: where he chose a pass back with a forward option on, the back pass was sure (1,00) and the best forward one was not (median 0,49-0,75), and worth far less once its loss was counted (own third: worth 1,27 against 0,19; the forward one's gain 1,42, its loss if missed 3,25). Over all forward options only 28-43% are believed at least even (median belief 0,19-0,38). Two readings:

1. **The forward receiver is seldom free.** Advancing the ball 20 m is worth little (1,27 -> 1,42) and losing it in his own third much (3,25): the same balance any possession-value model of real football gives. Real players still pass forward 64% of the time there and complete 82%: in a real match there is a free man ahead. This is option (a), the receiver's room, and it now has a source within reach: the StatsBomb 360 freeze frames (the positions of every visible player at each event), read once remotely in RUN 100.
2. **The engine's defender reacts to a pass at his next decision, not at once.** The passer believes the others move after 0,3 s (`thought.json`, arbitrary); in the engine a man without the ball keeps his act until his own decision time comes round (0,7-3 s, `latency.json`), unless the pass is his or the air ball his to contest. So the forward passes chosen arrive more often than the passer believes (middle third: believed 0,77, arrived 92,7%; final third inside: 0,68 against 89,0%). In a real match a defender reacts to the struck ball within a few tenths of a second.

Nothing changed (A5-bis). **Next:** the receiver's room from StatsBomb 360 (the nearest opponent to the receiver of real forward passes, and to every man ahead of the ball, against the engine's), and the defender's reaction to a pass; then the other metrics in the same way (fouls and cards, saves, offsides, take-ons).

## The receiver's room and the shot on target (2026-12-01, read-only, SIM 259)

**The receiver is freer in the engine than in a real match: option (a) does not hold.** `probes/statsbomb_receiver_room.py` on StatsBomb open data with 360 freeze frames (1. Bundesliga 2023/24, 34 matches, 29.011 open-play passes; only the men in the camera's view, so the real room is if anything overstated) against `examples/receiver_room_probe.rs` (seeds 42..61), both counting only the men within 35 m of the ball. The distance from each team-mate ahead of the ball (by more than 5 m) to the nearest opponent, median, and the same for the receiver of a forward pass:

| Zone of the ball | mates ahead, engine / real | forward receiver, engine / real |
|---|---|---|
| own third, inside | 6,80 m / 6,32 m | 9,55 m / 7,63 m |
| middle third, inside | 5,71 m / 4,71 m | 7,37 m / 6,40 m |
| final third, inside | 4,74 m / 3,06 m | 6,79 m / 4,22 m |

Real players pass forward to men with 4-8 m of room and the pass arrives about four times in five; the engine's man refuses forward passes to men freer than that. The cause of the ball that does not advance is in the passer's thought, not in where the receivers stand.

**A shot "on target" is the aim, not the ball.** `examples/on_target_probe.rs` (seeds 42..61): of the shots the engine records as on target (12,35 a match), 33,6% are blocked, **28,7% end in a goal kick**, 26,3% are saved, 10,9% are goals. `on_target` is judged geometrically at the strike (`ds-orchestrator` `resolve_shot`: the point aimed plus the miss, inside the goal mouth), not by where the ball goes; a ball that ends in a goal kick was not on target. `ds-reference` counts on target the shots not blocked (8,72 at 259), so about 3,5 a match are counted on target that went wide or over; by the sources' definition (a goal or a save) the engine's shots on target are about 4,6 against 8,68, which is also why its saves are few (3,98 against 6,57). The metric was covered for the wrong reason. Next: the definition in `ds-reference` (a goal or a save, fixed before measuring, DD-128's method), and why a shot aimed inside the frame ends wide.

## The measurement of 260

The first man to cut a pass goes once he has seen it struck (DD-134), the second reading of "Where the play lives". Measured on 42..101 with DD-128's definitions: **21 of 24 covered with the envelope** (as 259). What moved from 259: `interceptions` 77,60 -> 114,95 (envelope 99,03-144,18 touches the union, cop 0/1: above the source's interval, 75,89-103,83), `passes_accurate` 926,50 -> 900,17, `goals` 1,93 -> 2,10, `offsides` 5,30 -> 5,07, `take_ons_won` 23,15 -> 21,95, `crosses` 4,25 -> 3,38, `throw_ins` 28,87 -> 30,45, `clearances` 21,52 -> 21,87, `red_cards` 0,27 -> 0,12. The forward passes chosen arrive a little less often (`choice_zone_probe`, middle third flank 91% -> 83%), nearer the real 75-83%; the man on the ball still passes forward as rarely: the other half of the cause (the thought's imagined run, the opponent at a constant believed pace from the moment he reacts, where the engine's man accelerates from where he stands) is a choice of model put to the maintainer. Read, not tuned (A5-bis); a first version with no reaction (interceptions 127,33) was corrected before commit by the reaction the thought already declares, not by a number chosen on the metric.

## The tactic as a cause: its effects against a real side's way of playing (2026-12-01, read-only, SIM 260)

The maintainer's question (2026-12-01): besides the metrics, does a tactic do to the match what a way of playing does in a real one? No source labels a side's block or width; `probes/wyscout_style_effects.py` measures them from how each side played (Wyscout Serie A 2017-18, 760 side-matches: the block as the mean depth of its defending duels and interceptions, the width as the mean distance of its passes from the long axis) and reads each third of the side-matches; `examples/tactic_effects_probe.rs` gives each tactic of DD-122's grid to the home side against Mid/Normal (seeds 42..51, 10 matches a tactic) and measures the same for the home side (its tackles and interceptions for the block). The slopes are compared, not the levels; the real slopes mix a way of playing with a side's quality (a strong side presses higher and keeps the ball), the engine's are ten matches a cell.

| From low to high block | real | engine |
|---|---|---|
| depth of the defensive acts | 32 -> 44 m | 46 -> 52 m (Mid 51-53, High 52-53) |
| crosses | 12,5 -> 21,0 | 2,1 -> 3,9 |
| shots | 9,0 -> 14,2 | 10,6 -> 15,8 |
| shots conceded | 15,1 -> 8,5 | 15,9 -> 15,7 |
| ball won in the final third | 11,0 -> 21,5 | 10,8 -> 26,1 |
| forward passes | 52,8% -> 50,6% | 28,8% -> 30,4% |

| From narrow to wide | real | engine |
|---|---|---|
| passes' distance from the axis | 15,7 -> 18,5 m | 11,1 -> 12,5 m |
| crosses | 16,7 -> 17,0 | 4,0 -> 3,1 |

What it says: (1) the attacking slopes go the real way: a higher block crosses, shoots and wins the ball higher up more, so the tactic reaches the players' choices; (2) the engine's High block defends no higher than its Mid one (51-53 m both): two of the three heights are hardly different on the pitch; (3) its high block does not take shots away from the other side (flat, real -44%, quality included): it wins balls but does not keep them from shooting, to be read (space behind it?); (4) the engine plays narrower than a real side under every tactic (11-12,5 m from the axis against 16-18,5), and its wide tactic widens it little and brings no more crosses: the empty flank of "Where the play lives" again. Nothing changed (A5-bis).

## Shots on target by what becomes of the ball (DD-135, 2026-12-01, `ds-reference` only)

`ds-reference` now counts a shot on target as the sources do: the first act after it is a goal or a keeper's save (a claim is not one); a block, the woodwork, a goal kick or any other act says it was not. Before, it read the engine's `on_target`, the point aimed plus the miss judged at the strike, and 28,7% of those shots ended in a goal kick ("The receiver's room and the shot on target"). The definition is the sources', fixed before measuring (DD-128's method); no engine change, no `SIM_VERSION`. Twin `a_shot_is_on_target_by_what_becomes_of_it` (the same shot told on target by its aim, then saved or out for a goal kick). Measured on 42..101 at SIM 260: `shots_on_target` 8,80 -> **5,60** (union 8,68 ± 3,23; envelope 3,17-8,90 still touches it, cop 2/2): 21 of 24 with the envelope, as before. The gap is now seen for what it is: the engine's shots reach the frame about one in five (real one in three), which is also why its saves are few (3,98 against 6,57). Next: why a shot aimed inside the frame ends wide or over.

## Shots into the goal given as goal kicks (2026-12-02, read-only, SIM 260): a lead

`examples/on_target_probe.rs` (seeds 42..47) read the ball in the record's frame just before the goal kick that follows a shot told on target (28,7% of them, about 3,5 a match). In all 21 cases the goal kick comes 3-5 ticks after the strike, and just before it the ball is a few centimetres from the goal line, **inside the posts** (41-326 cm from the goal's centre; the post at 366) and **under the bar** (48-192 cm; the bar at 244), going in. Law 10 says a goal, or a keeper's save; the record says neither. `ball.rs::check_shot_crossing` judges a shot's crossing with `laws::in_the_goal_mouth` (the whole ball inside), and `keeper_meets_the_ball` returns true only with a save it tells, so in these cases either the crossing is not judged at all (another check takes the ball first: the referee's out of play, the net) or it is judged with other positions than the record's. To read next with one traced match; if it is a bug, it is the largest single cause of the few goals (2,10 against 2,68), the few shots on target (5,60 by the sources' definition) and the few saves. Nothing changed.

## The measurement of 262

The keeper meets a team-mate's back pass with his feet (DD-138), the cause of the lead above: the goal kicks after a shot "on target" were the attackers' direct kicks from an indirect free kick in the keeper's goal area (Law 13), given for the keeper's handling of a deliberate back pass, 8 in seed 42's match (now 0). Measured on 42..101 with DD-128's definitions: **21 of 24 covered with the envelope** (as 260). What moved from 260: `goals` 2,10 -> 1,77, `shots_on_target` 5,60 -> 5,15, `shots` 26,52 -> 22,67, `corners` 12,97 -> 13,50, `interceptions` 114,95 -> 119,52, `penalties` 0,13 -> 0,07, `free_kicks` 31,22 -> 27,42, `goal_kicks` 16,65 -> 14,52, `throw_ins` 30,45 -> 29,15, `aerial_duels` 4,45 -> 4,77, `clearances` 21,87 -> 23,02. The goals fall although the shots taken from those free kicks could not score: what they changed is elsewhere (the keeper now has the ball at his feet under pressure; the attackers had a set piece in the box every few minutes), to be read. Still open: the taker of an indirect free kick shoots direct although his kick cannot score (Law 13: he should know it); with no back pass handled the indirect free kicks in the box are now few, those of offside far from goal. Read, not tuned (A5-bis).

## Every metric as an effect, again at SIM 262 (2026-12-02, read-only)

The maintainer's order of 2026-12-02: the analysis of 2026-12-01 again, on main at SIM 262, with three new readings (the value of a possession, the defending shape, the context).

**Where the play lives** (`choice_zone_probe`, seeds 42..61): as at 260. The engine plays 536 acts a match in the middle of its own third (real 194) and 6,6 on the flank of the final third (real 107); its passes go forward 33% of the time in its own third (real 64%) and arrive 98% of the time (real 82%); its forward receivers have more room than real ones (9,4 m against 7,6, `receiver_room_probe`).

**The value of a possession by zone** (`probes/wyscout_possession_value.py`, 380 Serie A matches; `examples/possession_value_probe.rs`): the share of a side's acts after which the same possession has a shot. Real, inside / flank: own tenth 2,1% / 2,3%; 40-50% 7,6% / 5,8%; 60-70% 12,7% / 8,6%; 70-80% 25,1% / 10,7%; 80-90% 52,1% / 11,4%. Engine, inside: 1,8%, 4,8%, 13,8%, 25,7%, 56,4%. **The engine's game is worth, zone by zone, about what a real one is**; its player does not know it: the value of a space he reads grows by a linear, unsourced term (`1 + near`), 1,27 -> 1,42 for twenty metres up the pitch, where the real and the engine's own possession value grows four to five times from the own third to the middle. This is the cause of the forward pass worth too little in the thought (the maintainer: "il passaggio in avanti vale più di un passaggio all'indietro"); the source to read it from is this table.

**Forward by the score and the minute** (the same probes): real forward passes 49,5% ahead, 51,0% level, 51,2% behind in the first 75 minutes, 49,1 / 53,5 / 53,2% in the last 15: the context moves the forward share by 2-4 points. The engine: 31,4 / 30,0 / 30,7%. The engine is low in every state; the context is not the main cause (the probe's late rows for the engine are missing: it reads the minute per half, to be fixed).

**The defending shape** (`probes/statsbomb_defending_shape.py`, Bundesliga 2023/24 with 360 frames and Serie A 2015/16 events; `examples/defending_shape_probe.rs`, the same 35 m window):

| | engine | real |
|---|---|---|
| passes with no opponent within 2 m of the line | 91,8% | 71,9% |
| passes with one opponent in the lane: complete | 94,8% | 70,9% |
| preventive marking: the opponents left in the passer's half while he attacks, distance to the nearest of his team-mates (median; within 5 m) | 7,6 m; 25,0% | 5,3 m; 45,4% |
| open-play shots blocked | 37,4% | 24,9% |

Read with LUNA and partita vera: the engine's passer almost never passes through a covered lane, and when he does the man in it almost never cuts it (the lane cover is weak, the passer too careful: the same root as the play that does not advance); the preventive marking is weaker than a real side's (no one marks the men left up while his side attacks: `defend` offers `Mark` only when the opponents have the ball); a shot is blocked by any opponent whose reach covers its path, always (`technique.rs`: a body in reach is a wall), where a real defender must choose to throw himself in and the ball passes between legs. And a man without the ball never chooses to obstruct a runner with his body (bodies are solid and runners go round them, `spatial.rs::way_round`, but no act puts a body in a run, and no contact off the ball weighs strength). Nothing changed (A5-bis).

## The measurement of 263 (chain order 003b-1, 2026-12-03)

**Probe rule:** a possession ends only at the other side's next on-ball act (Duel/Foul/Offside/Interruption/own-goal tag 102 don't end it); a goal = side's Shot/Free Kick tag 101 (never a Save attempt) + other side's tag 102 during a running possession. Goal events: 1017 total (853 Shot/Shot, 89 Free Kick/Penalty, 36 Free Kick/Free kick shot, 2 Free Kick/Corner, 37 own goals: 30 Touch, 4 Clearance, 2 Head pass, 1 Simple pass). Credited: 1008 (own goal during running possession not credited). Not credited: 9 (same side as running possession, follow other side's Save attempt). Possessions: 119180. Share: 1008/119180 = 0.0084577949320355766 (0.845779%). Not 1019: both `events_Italy.json` and `matches_Italy.json` contain 1017 goals (37 OG), verified by `target-oc/compare_003b1_match_scores.py`. Old share was 853/136431 = 0.00625224472443946.

**Zone worth (re-measured with the same rule):** `zone_worth.json` inside [0.00242..0.10880], flank [0.00345..0.01111]. Old (003b engine): inside 0.064..12.805, flank 0.000..3.448.

**Metrics coverage:** 21/24 covered (uncovered: crosses, aerial_duels, interceptions — same as 003b and SIM 262). Goals engine 2.28 vs union 2.68 (ratio 0.85), own_goals 0.37, shots 23.82, shots_on_target 5.33.

**Forward share by zone (engine 003b-1, seeds 42..101):** own third inside 31.3% (003b was 32.3%, 262: 32%, real 64.0%). Full table in `003b-1-choice-zone.txt`.

**Engine goal-after table (003b-1, seeds 42..101):** from `003b-1-pv-probe.txt` (e.g. 90-100 inside 14.916%, 80-90 inside 2.480%). Real new table from `003b-1-real-after.txt`: inside 0.242/0.375/0.553/0.812/0.841/1.129/1.279/2.231/5.310/10.880; flank 0.345/0.354/0.424/0.681/0.731/0.846/1.090/1.237/1.225/1.111. Old 003b engine table in `possession_value_42_101.txt`.

**What changed vs 003b:** share 0.0084577949320355766 vs 0.00625224472443946; goals 1017 vs review's 1019; zone worth ranges updated; 21/24 metrics covered (same as 003b).

## The measurement of 264 (2026-12-14, Claude Code)

Same command, `--seeds 42..101`. SIM 264: the coverage of the pressure kept across a carrier's absence (no re-entered `Pressure` after every pass) and the per-mate miss in the three pass readings that still used the passer's own (`CHANGELOG-SIM.md` §264). **21 of 24 covered**, as 263; uncovered `crosses` 3,15, `aerial_duels` 4,67, `interceptions` 121,83 (the same three). Goals 2,35 (263: 2,28), own goals 0,43 (0,37), shots 24,10 (23,82), on target 5,90 (5,33), passes 1048,52, saves 4,02, stoppage 1,67/4,25. No number moved.

## The next measurement
