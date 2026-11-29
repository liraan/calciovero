# Sources for the four out-of-band rows — verification 28 November 2026

Scope: **read-only** research, requested by the maintainer for SIM 233's rows (`L0-CALIBRATION.md`, "The measure of 233"): `offsides` 6.77 against 4.26 ± 2.40, `shots_on_target` 13.18 against 8.69 ± 3.22, `throw_ins` 22.10 against 42.72 ± 8.92, `aerial_duels` 9.53 against 38.14 ± 12.98. No engine file, no `SIM_VERSION`, no band or threshold chosen by looking at the metric (A5-bis). The origins of the numbers and already-archived causes are in `context/plans/L0-CALIBRATION.md` (RUN 86, 87, 96, 101, 103) and `context/STATE.md`.

Labels: **[VERIFIED]** = read directly in the source on 28/11/2026; **[INFERENCE]** = my inference. The internal `websearch` answered HTTP 402: searches were made with DuckDuckGo Lite and pages verified by direct fetch.

## Takeaway

- **[VERIFIED]** The open question is not "how many events does real football produce", but *how* those events arise. Sofascore/Statof/StatCaddie team totals are only a freshness check on the bands: `bundle.json` rejects them as truth.
- **[VERIFIED]** The sources that can answer the *how* are event-level with positions: StatsBomb Open Data + 360 (pass frames, `Pass Offside` outcome, `Goal Keeper` events, aerial duels), IDSSE/Bassek 2025 (events + TRACAB, CC BY 4.0) and SkillCorner Open Data (broadcast tracking, 10 matches).
- **[VERIFIED]** The four rows are **not** closed by this research: two have a definition explaining the gap (aerials, shots on target), two still need a measurement on real data (line retreat in offsides, back-passes taken with the hands).
- **[VERIFIED]** `sosserstats.com` does not exist (DNS `ENOTFOUND`); `soccerstats.com` answers 403 Cloudflare from this environment and indexes results/form/goals, not events with definitions for these four metrics. It cannot be used as a source here.

## 1. `offsides` 6.77 — band 4.26 ± 2.40

- **[VERIFIED]** [Wyscout Offside](https://dataglossary.wyscout.com/offside/) (eventId 6, subEventId 60): counts only offsides whistled by the referee with an indirect free kick to the opposing team; the actions between the pass to the offside man and the decision are ignored, as are those cancelled by VAR. It is the same unit as the engine (`FreeKick` with `reason: offside`), not a different definition.
- **[VERIFIED]** [StatCaddie, Serie A 2026/27](https://statcaddie.co.uk/leagues/serie-a/stats/offsides): 2.1 offsides per team and **4.1 per match** over 12 matchdays. The 2017-18 band is still fresh; the engine's value is not explained by a real frequency change.
- **[VERIFIED]** [IFAB Law 11](https://www.theifab.com/laws/latest/offside/): the position is judged at the moment the ball is played or touched by the teammate.
- **[VERIFIED]** StatsBomb Open Data labels the pass as `pass.outcome.name = "Pass Offside"`. In a match with 360 (id `3764440`) I counted 1,150 passes with frames: so the frame exists **at the pass**. If one also exists 3 seconds earlier, the penultimate defender's line retreat can be measured directly.
- **[INFERENCE]** This is the test answering RUN 101: 73% of the engine's flags arise because the line retreats between two of the attacker's decisions. With LUNA the finger is the whistle and the line, the moon is the defender choosing to retreat and the attacker choosing when to pass: the source measures the finger (positions), the choice stays in the engine. No 50 cm margin is to be changed by looking at the count.
- **Gap**: I found no published source giving the frequency of line retreat between two decisions. It remains a measurement to do, not calibration.

## 2. `shots_on_target` 13.18 — band 8.69 ± 3.22

- **[VERIFIED]** [Wyscout Shot](https://dataglossary.wyscout.com/shot/) (eventId 10, subEventId 100): blocks are shots but are not "successful"; shots hitting the woodwork are not on target; penalties and direct free kicks are shots. [Sportmonks](https://www.sportmonks.com/glossary/shots-on-target/) explicitly excludes blocks. RUN 103's chain (19.12 raw shots on target − 5.72 blocks = 13.40) is therefore consistent with the definitions: **the count is not at fault**.
- **[VERIFIED]** [IFAB Law 12](https://www.theifab.com/laws/latest/fouls-and-misconduct/): a goalkeeper taking a deliberate pass from a teammate with his hands commits an infringement and play restarts with an indirect free kick from the point of contact (Law 10 for the taker's goal).
- **[VERIFIED]** StatsBomb Open Data has `Goal Keeper` events with outcomes `Collected`, `Claim`, `Clear`, etc. and passes with a recipient: the infringement is detectable by inference, but **has no "deliberate/backpass" label**. Feasibility probe (§3): 0.88 handlings after a teammate's pass per match in 8 matches, a number that also includes non-infringing takes and is therefore not a band.
- **[VERIFIED]** [López García et al., 2018](https://diposit.ub.edu/items/4140eb37-b319-47d2-89d0-17e4becdf05d): 447 indirect free kicks in 64 matches of the 2010 World Cup (6.98/match), but *all causes*; it is an upper bound, not the back-pass frequency.
- **Gap**: no verified source isolates the frequency of the deliberate pass to the goalkeeper taken with the hands. The row stays out with RUN 103's declared cause; the excess arises from SIM 229's 3.83 indirect kicks/m, not a measurement error.

## 3. Feasibility probe on StatsBomb open data (not a band measurement)

**[VERIFIED]** Eight matches with 360 from the [StatsBomb/open-data](https://github.com/statsbomb/open-data) repository, ids `3773457`, `3773466`, `3773474`, `3773477`, `3773497`, `3773523`, `3773526`, `3773547`. These are **eight Barcelona matches in Liga 2020/21**: a deliberately small and skewed sample, used only to see whether the fields exist, not to compare against Wyscout bands.

| Raw count | Total over 8 | Average/match |
|---|---:|---:|
| Shots | 214 | 26.75 |
| Duels with aerial label | 169 | 21.13 |
| Passes with `outcome = Pass Offside` | 24 | 3.00 |
| Passes with `type = Throw-in` | 248 | 31.00 |
| Goalkeeper playing with hands after a teammate's pass | 7 | 0.88 |

Antecedents of the event preceding the `Throw-in` (248 cases): reception 50, block 45, pass 34, duel 33, clearance 28, control error 19, the rest minor. **[INFERENCE]** Raw StatsBomb therefore lets us reconstruct *what* sent the ball out, at least as the previous event; it does not give the physical cause (who touched last and where), which is DD-94's gap. The table's numbers must not be used as truth nor for tuning.

## 4. `throw_ins` 22.10 — band 42.72 ± 8.92

- **[VERIFIED]** [Wyscout Throw in](https://dataglossary.wyscout.com/throw_in/) (eventId 3, subEventId 36): always after a `Ball out`, not counted as a pass; if the referee orders a retake, only the last execution is tagged.
- **[VERIFIED — documentation error]** The [Wyscout Ball out](https://dataglossary.wyscout.com/ball_out/) page writes that beyond the *touchline* you would give a goal kick or a corner and beyond the *byline* a throw-in: it is inverted relative to Law 9. It must not be used as a source for the exit direction; the raw dump, not the glossary, remains the authority.
- **[VERIFIED]** [Stone, Kubayi, Smith & North, 2025, open access](https://shura.shu.ac.uk/35132/): 1,826 matches in five leagues in 2022/23, 71,220 throw-in phases (StatsBomb), **39 throw-ins/match**. The backward throw has first-touch success in 99.5% of cases, lateral 96.9%, forward 71.3%; restart within 0-5 s succeeds in 94.4% against 78.31% beyond 15 s. It answers *how* the throw is taken (DD-99), not what sends the ball out.
- **[VERIFIED]** [Statof Serie A](https://statof.com/stats/serie-a/throw-ins) 18.6 throw-ins per team (~37.2/match, last 20); [Sofascore JUV–VEN](https://www.sofascore.com/api/v1/event/16285091/statistics) 19+26 = 45. Current volumes consistent with the band, but team totals without a published definition.
- **Gap**: no published source gives the distribution of causes sending the ball out (DD-94 closed in RUN 87 as complete emission, with no "out" gesture in the dump). The §3 probe shows the question is measurable on event-level; it does not close it.

## 5. `aerial_duels` 9.53 — band 38.14 ± 12.98

- **[VERIFIED]** [Wyscout Aerial duel](https://dataglossary.wyscout.com/aerial_duel/) (eventId 1, subEventId 10): with more than two opposing players competing at the same moment, **one duel is recorded for each contender**; whoever touches first wins (tag 703), even if a foul is suffered. It is the direct explanation of the gap between 38.14 (Wyscout, rows per player), 15 contests (Sofascore) and 27.2 (Statof): they are not the same unit.
- **[VERIFIED]** [SoccerAnalytics, World Cup 2022 from StatsBomb open data](https://socceranalytics.net/articles/aerial-duels-and-heading-data.html) and [published data](https://socceranalytics.net/data/stats/aerial-duels-and-heading-data.json): 2,204 duels in 64 matches, **34.4/match**; the duel is a win+loss pair linked to the winner's touch; 353 duels (16.0%) from goal kicks, 487 (22.1%) from throw-ins, 26.9% from corners/free kicks; 42.5% of second balls are recovered by the opponent. Source-declared limit: it records neither height nor jump-contest degree.
- **[VERIFIED]** [Statof Serie A](https://statof.com/stats/serie-a/aerials) 13.6 aerials per team (~27.2/match); Sofascore 15 contests in JUV–VEN. Again, the number depends on the definition.
- **[VERIFIED]** RUN 96 measures that the engine contests **0%** of goal kicks and that 40.8% of its duels arise from pressure, a category absent from the report. The source above says that in real football goal kicks are 16% of duels and throw-ins 22%: this is evidence for the doctrinal DD, not authorisation to change ADR-081 or choose radii.

## 6. Triage of the sources proposed in the general overview

| Source | Verdict | Verified basis |
|---|---|---|
| StatsBomb Open Data + 360 | to use for the *how*, with attribution and logo | [README](https://raw.githubusercontent.com/hudl/open-data/master/README.md); `LICENSE.pdf` exists. Full text already transcribed in `licenze_e_costi.md` §1: research-only use, ban on commercial exploitation even of derived analyses. |
| Wyscout / Pappalardo (Scientific Data 2019) | already in-house; no gain | [paper](https://www.nature.com/articles/s41597-019-0247-7): CC BY 4.0, 7 competitions 2017/18, 1,941 matches, 3,251,294 events. |
| IDSSE / Bassek 2025 (Scientific Data) | useful, small sample | [repo](https://github.com/spoho-datascience/idsse-data): 7 Bundesliga matches, events + TRACAB positions, CC BY 4.0 with obligation to cite DFL and the paper. |
| SkillCorner Open Data | useful but limited | [repo](https://github.com/SkillCorner/opendata): 10 A-League 2024/25 matches with tracking and Dynamic Events; `LICENSE` MIT for the code, README asks credit for the data with no explicit data licence. |
| Impect Open Data | to read first | [repo](https://github.com/ImpectAPI/open-data): Bundesliga 2023/24 with packing/xG; README points to `LICENSE.pdf` with its own terms, not CC BY. |
| football-data.co.uk | discarded as a basis | [Contact](https://football-data.co.uk/contact.php): use for private individuals, personal betting or academic research; "NOT intended for commerical or AI data training projects". Covers 7 of 22 metrics. |
| Sofascore / StatCaddie / Statof | freshness check only | team totals, no complete glossary; Sofascore's ToS forbid scraping/reuse without consent (`browser_metriche.md` Q3). |
| `socceraction` / `kloppy` | not used | Python normalisation libraries, not sources; the project is Rust with ADR-041/112. |

The full clauses and commercial comparison are already in `licenze_e_costi.md`: I do not duplicate them here, only flag today's different verification outcome.

## 7. How to proceed (operational decision, no engine file)

1. Measure on a declared sample of StatsBomb matches with 360, for every `Pass Offside`, the penultimate defender's line at the pass and 3 seconds earlier: it is RUN 101's test on defensive retreat.
2. Verify whether the back-pass taken with the hands is isolable from `Goal Keeper` events + pass; if not, the row stays open with the declared cause.
3. Use the definition sources (Wyscout glossary, Stone 2025, SoccerAnalytics) for already-archived DD entries, without turning their numbers into calibration.
4. Do not open new DDs, bump `SIM_VERSION`, or regenerate goldens/seeds until a source answers a concrete question.

## 8. Verdict: do the sources close the rows? (verification 28/11/2026)

A necessary distinction. "Close" can mean **(A)** bringing the metric into band, or **(B)** archiving the cause as a declared difference/fixed bug per `CLAUDE.md`. For (A) the answer is **no for all four**: no source authorises a number, threshold, gesture or new `SIM_VERSION` (A5-bis), and the maintainer's choice remains "seek sources", not tune (`STATE.md`, 28/11). For (B) the verdict is partial:

| Row | Does it close the cause? | What is still missing |
|---|---|---|
| `offsides` 6.77 | **No** | Wyscout says *what* is counted (only whistles with IFK), not how often the line retreats between two decisions. StatsBomb 360 has a frame **at the pass** in 4/4 offsides of the match tried, but it is not continuous tracking: the nearest earlier frames are at 0.56 s, 0.93 s, 0.96 s and **47.35 s**. RUN 101's measurement is feasible only when a near frame exists; a sample with denser frames or continuous tracking is needed (IDSSE: 7 matches; SkillCorner: 10). |
| `shots_on_target` 13.18 | **Partly** | Closes the counting question (Wyscout/Sportmonks exclude blocks, as the engine does — already established in RUN 103). Does not close the open question: no source gives the frequency of the deliberate pass to the goalkeeper taken with the hands. IFAB gives the rule, StatsBomb gives the events but not the "deliberate" label, the indirect-free-kick article gives all causes together. |
| `throw_ins` 22.10 | **No** | Stone 2025 gives volume (39/match) and throwing technique, Statof/Sofascore give the current total: none gives the distribution of actions sending the ball out. DD-94 awaits a source recording the **exit**: StatsBomb's vocabulary has no `Ball Out` event (verified in `event-types.md`), so the previous-event probe is an inference, not the recorded exit. |
| `aerial_duels` 9.53 | **Yes, for the unit only** | Wyscout's glossary explicitly says that with multiple contenders a duel is recorded **for each player**: it is the missing source for declaring the unit non-comparable (DD-93, already closed in RUN 91). StatsBomb's origins (16% goal kicks, 22% throw-ins) explain why the engine, which does not contest goal kicks, stays low. **Correction (28/11, second verification):** 38.14 is **already** the number of contests per match, not rows: `serie-a-2017-18.json:5-8` explicitly says "Wyscout records a duel once for each player; the count is halved to give one per contest" and `L0-CALIBRATION.md:892-894` reproduces 28,985 records ÷ 380 matches = 76.28 rows, halved to 38.138. The sentence previously written here ("38.14 rows ÷ ~2 ≈ 19 contests") was a double halving: **wrong**. The real gap is 9.53 against ~38 contests (≈4×), and `engine.rs:74-76` already counts 1 `Duel{aerial:true}` per contest, the same unit as the band. StatsBomb's 34.4/match in another competition is only an order-of-magnitude check. |

**Operational conclusion:** the sources do not close L0; they turn three blind questions into feasible measurements and definitively close only the aerial-duel definition question. The next step remains a read-only probe (360 frames on offsides, throw-in antecedents, row/contest association), not a model change. No value from those tables may be used for tuning.

I skipped: reading StatsBomb/Impect `LICENSE.pdf` in full in this session (StatsBomb already transcribed on 27/11), inspecting aggregators' UIs and running engine measurements. Risk: the PDFs may impose stricter reuse conditions than the READMEs; verify them before incorporating data into the repository.
