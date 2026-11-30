# Credits for the real sources

Index of the real statistical sources imported into the L0 reference. Each provider
lives in **one single file**: to remove it, just delete that file and its row
in this index. The numbers are measurements, not parameters; no number has been
chosen by looking at the engine (A5-bis). Aggregate sources are not truth about
the players' choices (ADR-116, real match + LUNA).

| File | Mandatory credit | URL | License — exact text | Role | Dataset |
|---|---|---|---|---|---|
| `sources/openplay.json` | **openplay (Noah Bair)** | https://github.com/nlbair/openplay/releases/tag/data-v0.1.0 | `CC BY 4.0 (declared by the maintainer 29/11/2026); literal LICENSE of the repo: 'You may share and adapt the data for any purpose as long as you give credit' -- full text in CREDITS.md; the LICENSE file does not explicitly name CC BY 4.0` (see literal text below) | `truth`, `event`, `actor_attributable: true` | 60 (5 leagues × 12 seasons, 2014-15…2025-26) |
| `sources/openplay_players.json` | **openplay (Noah Bair)** | https://github.com/nlbair/openplay/releases/tag/data-v0.1.0 | `CC BY 4.0 (declared by the maintainer 29/11/2026); literal LICENSE of the repo: 'You may share and adapt the data for any purpose as long as you give credit' -- full text in CREDITS.md; the LICENSE file does not explicitly name CC BY 4.0` (see literal text below) | `estimate`, `player`, `actor_attributable: true` | 10 (5 leagues × 2 seasons: 2017-18, 2025-26; 50 positions, 7 `characteristics` derived) |
| `sources/football-data.json` | **Football-Data.co.uk** | https://www.football-data.co.uk/mmz4281/ | `NOT intended for commerical or AI data training projects (https://www.football-data.co.uk/contact.php); the maintainer accepts the challenge (29/11/2026)` — literal clause below | `cross-check`, `aggregate`, `actor_attributable: false` | 20 (10 top flight + 10 lower leagues; 5 leagues × 2 seasons: 2017-18, 2025-26) |
| `sources/skillcorner_opendata.json` | **SkillCorner** (joint initiative SkillCorner + PySport) | https://github.com/SkillCorner/opendata | `MIT License, Copyright (c) 2020 SkillCorner. https://skillcorner.com` — full text below. No separate LICENSE for the CSVs; README: `if you use the data, we kindly ask that you credit SkillCorner` — **grey area**, declared below | `research`, `phase`, `actor_attributable: true` — **never truth** | 2 (phases_of_play: 20 matches/8834 phases; dynamic_events: 20 matches/94361 events) |
| `sources/openplay_formations.json` | **openplay (Noah Bair)** | https://github.com/nlbair/openplay/releases/tag/data-v0.1.0 | `CC BY 4.0 (declared by the maintainer 29/11/2026); literal LICENSE of the repo: 'You may share and adapt the data for any purpose as long as you give credit' -- full text in CREDITS.md; the LICENSE file does not explicitly name CC BY 4.0` (see literal text above) | `research`, `spell`, `actor_attributable: true` — **never truth** | 1 (245.468 spells, 26.547 matches, 23 formations, 125 competition/season pairs over 16 comps) |
| `sources/metrica_symmetrica.json` | **© Metrica Sports** (data) + **Yang Peduto** (symmetrica code) | https://github.com/metrica-sports/sample-data ; https://github.com/yangpeduto/symmetrica | `DATA: LICENSE NOT DECLARED (no LICENSE file in the repo); literal README: 'Please be responsible with the use of this data.' / 'If you use it for anything public, please aknowledge the source.'` — `CODE: MIT License, Copyright (c) 2026 Yang Peduto` — full text below | `research`, `team-side aggregate`, `actor_attributable: false` — **never truth** | 2 (2 anonymized matches + pre-existing local measure in `block.json:16`) |

The new rows are **tactical** sources, not match statistics: none of them is truth and none imposes values on the squads (ADR-116, DD-121). To remove each source: delete the file and its row in this index (details in §Removal). The sizes are: `skillcorner_opendata.json` 14428 byte, `openplay_formations.json` 18836 byte, `metrica_symmetrica.json` 5249 byte — all under the 200 KB required for new files.

`sha256` of `openplay.json`: `7529b1c4890819ed868978cd54d40f66aca913481850211e96e074b432919803`
— SHA-256 of the raw `team_match_stats.parquet` file from the `data-v0.1.0` release,
not of the JSON. `sha256` of `football-data.json` is the hash of a canonical
`URL SHA256` manifest (20 rows, one per CSV, 10 top flight + 10 lower leagues), listed
in the `provenance_note` field. `openplay_players.json` has no `sha256` field
in its schema: the hashes of the two raw files are in the `provenance_note` field:

- `player_match_stats.parquet`: `0acfaeb979ac67faede18d388181c20a5e65a4c2b79c646f5e87d96c9279366d`
- `lineups.parquet`: `696dbf1cae092803894c5f2298c60bca6fb9eaaa6cb1c0e843b115121c39db76`

## openplay provenance — literal LICENSE text

From the file https://github.com/nlbair/openplay/blob/main/LICENSE (copied
literally, including the trailing space after `pages.`):

```text
You may share and adapt the data for any purpose as long as you give credit:

    openplay (Noah Bair), https://github.com/nlbair/openplay

The underlying match event data was collected from public match pages. 

Rights holders who want material removed can email noahlbair@gmail.com.
```

Transparency note: the LICENSE **does not** contain the string `CC BY 4.0`; the
CC BY 4.0 designation is declared by the maintainer on 29/11/2026 and must be
treated as such. The text above is the effective published license and must not
hide that the raw data comes from public match pages and that rights holders
can request removal by writing to `noahlbair@gmail.com`.
The statistics derive from events attributable to players (the release also has
`player_match_stats.parquet` with the same per-player counts); the JSON files
nevertheless report per-match totals, so the truth role must be verified by the
maintainer in the manifest before linking them as `truth`.

## Per-player estimates — openplay_players.json

They serve to guide squad compilation, not to tune the engine. Method: for each
player, minutes and counts of the 17 metrics are summed over the league/season;
players with fewer than 900 total minutes (about 10 matches) are discarded; the
per-90 value is `sum * 90 / minutes_played`. Mean and sample SD (`ddof=1`, 3
decimals) are computed among the qualified players of each role. `matches` counts
the distinct matches with at least one qualifier for the role, `players` counts
the qualifiers. Players with only a `Sub` position and no starting position are
excluded.

Mapping of the 16 source codes to the 5 roles (also reported in the `definition`
field of each position and in `provenance_note`):

| Role | `lineups.position` codes |
|---|---|
| `goalkeeper` | GK |
| `defender` | DC, DL, DR |
| `midfielder` | DMC, DML, DMR, MC, AMC |
| `winger` | ML, MR, AML, AMR, FWL, FWR |
| `forward` | FW |

**What was omitted and why**: generating all 12 seasons the file was 1.134.046
bytes, over the 500 KB limit; only **2017-18 and 2025-26** were therefore kept
(10 datasets, 50 positions, 192.566 bytes). The 10 seasons 2014-15, 2015-16,
2016-17, 2018-19, 2019-20, 2020-21, 2021-22, 2022-23, 2023-24, 2024-25
**are not included**. No role was omitted for low numbers: all 50 roles have
at least 20 qualified players. No number was chosen by looking at the engine
(A5-bis): they are declared real averages. They are estimates of average
production, not truth about choices; the LUNA filter applies (ADR-116, real
match + LUNA: agency is in HOW one executes, not in WHICH gesture; tactics only
give tendencies).

**`characteristics`**: the 7 derived characteristics (`maximal_force`,
`game_reading`, `decision_making`, `risk_management`, `finishing`, `left_foot`,
`right_foot`) are **estimates derived from real sources to guide squad building,
NOT simulator tuning values**: they must be treated as observed data in L2, not
as L0 truth. The names are exact (`ds-calculator/src/lib.rs:54-81`, `name()` :88-97);
the attributes belong to the **player**, not to the gesture and not to the
manager (FM/LUNA). Each value is 0..1 with sample mean/SD (`ddof=1`) and the
derivation formula is written in `definition`.

Formulas (all from real columns, no engine numbers):

- `finishing` = `0.6*(goals/shots)+0.4*((shots_on_target-goals)/shots)`;
  `shots_on_target` includes goals, so the non-goal part is used to avoid
  counting them twice.
- `game_reading` = `0.4*(passes_completed/passes)+0.3*(progressive_passes/passes_completed)+0.3*min(key_passes_per90/1.959,1)`.
- `decision_making` = `(passes_completed+shots_on_target+dribbles_completed)/(passes+shots+dribbles)`:
  denominator = real attempted actions.
- `risk_management` = `0.35*(1-min(fouls_committed_per90/2.041,1))+0.35*(dribbles_completed/dribbles)+0.30*(forward/(forward+backward))`,
  with direction from `events::x/end_x` (`end_x > x` = forward).
- `maximal_force` = `0.7*(aerials_won/aerials)+0.3*min(headed_shots_per90/0.676,1)`:
  **behavioural proxy** for aerial duels, not a measure of strength.
- `left_foot`/`right_foot` = share of shots with `q_LeftFoot`/`q_RightFoot` over all foot shots
  (`shots.parquet::body_part`, openplay qualifiers); head/other excluded,
  complementary (sum 1).

The anchors `1.959` (key passes/90), `2.041` (fouls/90), `0.676` (headed shots/90)
are **observed** p95 values over the 3344 real qualified players, declared by
registration and not tuned on the engine or on L0 bands (A5-bis).

**Characteristics omitted and why**: `explosive_force`, `acceleration`,
`max_speed` — openplay has no speed or strength/explosiveness data; they were
not derived from contacts. `left_foot`/`right_foot` are omitted for
**goalkeepers** in all 10 datasets: they have fewer than 20 players with foot
shots (usually 0-3), so no estimate was invented. The other 40 positions have
all 7 characteristics; the 10 goalkeepers have 5.

## Lower leagues — football-data.json

Added 10 datasets with codes **I2=Serie B, E1=Championship, SP2=Segunda
Division, D2=2. Bundesliga, F2=Ligue 2**, seasons 2017-18 and 2025-26. Same
format as the 10 existing datasets: `role: cross-check`, `granularity: aggregate`,
`actor_attributable: false`, literal clause unchanged. The `sha256` now covers
the 20 CSVs.

- **F2 2017-18 (Ligue 2)**: the CSV does not contain the columns `HF` and `AF` (it has
  `HFKC`/`AFKC`, which are free kicks conceded, not fouls committed). The
  `fouls` metric **was not calculated** and was not invented: the dataset has
  6 metrics instead of 7.
- **F2 2025-26**: 1 row with missing statistics was discarded (306 -> 305
  matches); no value was invented.
- The other 9 CSVs all have the 14 required columns and no missing rows.

## football-data.co.uk clause — literal text

From the page https://www.football-data.co.uk/contact.php, section *Fair data
usage policy*:

> It is NOT intended for commerical or AI data training projects which may involve the use of automated bots/scrapers placing heavy data demands on the host server.

Il maintainer ne accetta la contestazione (29/11/2026): the source enters as a
**cross-check aggregate**, not as truth and not as training. The CSVs are
aggregate team states: they do not say how a player read the scene and chose
HOW to act.

## Tactical sources — literal licenses and grey area

### SkillCorner Open Data

`LICENSE` of the repo (https://github.com/SkillCorner/opendata/blob/master/LICENSE), full text:

```text
The MIT License

Copyright (c) 2020 SkillCorner. https://skillcorner.com

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

The MIT covers the **Software** (the repo's code and documentation), not a
separate data license. The README (`master` branch) says literally:

> Thus, if you use the data, we kindly ask that you credit SkillCorner and hope you'll notify us on Twitter so we can follow the great work being done with this data.

and in the *Motivation* section:

> Provide access to tracking data to researchers and the sports analytics community.

**Declared contradiction (with evidence)**: the brief described the license as
«open per ricerca con credito, uso commerciale richiede accordo separato». The
repo **does not** contain the `research-only` clause nor an explicit commercial
prohibition for the CSVs; the only file license is the MIT above. The phrase
«commercial use requires a separate SkillCorner licence» was found on a
third-party page (Hugging Face `peggy44/PremierLeague25-26`), not in the
SkillCorner source. The grey area therefore remains: mandatory credit required,
commercial coverage of the data **not verifiable** from the published license.
Second declared contradiction: the README says «10 matches», but `data/matches/`
contains **20** directories and `data/matches.json` **20** entries
(competition_id 61, season_id 95, 2024-11-23 … 2025-05-17). All 20 were
imported with the provider's high/medium/low_block labels.

### Metrica Sports + symmetrica

The data repo https://github.com/metrica-sports/sample-data contains only
`README.md`, `data/`, `documentation/` — **no LICENSE file**. Literal text
of the *Legal stuff* section:

> - Please be responsible with the use of this data.
> - If you use it for anything public, please aknowledge the source.

(`aknowledge` is the spelling in the original text). The data therefore have
no clearly declared license: **they are not truth**, they were not downloaded
into the bundle and must not be redistributed as raw files. The code at
https://github.com/yangpeduto/symmetrica is MIT, full text:

```text
MIT License

Copyright (c) 2026 Yang Peduto

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

symmetrica README, *Credits*: «Tracking and event data: © Metrica Sports,
published as open sample data. Built by Yang Peduto». The same README states
«The raw data is downloaded from Metrica's repository into `data/` and is not
redistributed here». The values reported in the JSON are those **published**
in the *Results on the Metrica sample games* table (2 matches, 4 teams), not a
recalculation and not a tuning.

### openplay — three files

The formations come from the same provider as `openplay.json` and
`openplay_players.json`, but live in their own file. **To remove openplay,
three files must be deleted**: `sources/openplay.json`,
`sources/openplay_players.json`, `sources/openplay_formations.json`, and their
three respective rows in this index. The raw file is
`formations.parquet` (6.255.372 bytes, sha256
`279615d3899eca34e4fe359f7fbdc66b890bd5227c857ef7daea0611e57ecf4e`), not
present in the bundle.

## Derivation rules (A5-bis) and mapping to BlockHeight/Width

- **SkillCorner — declared rule**: the labels `high_block`,
  `medium_block`, `low_block` are the provider's (`phases_of_play`), not
  thresholds chosen by us. Mean and SD are computed on rows with non-null
  values (`ddof=1`, 3 decimals), sample 20 matches/8834 phases; the `n` count
  is reported for each mean. For pressure: `high = overall_pressure_start
  in {high_pressure, very_high_pressure}`, `low = in {low_pressure,
  no_pressure}`, only on the 16.604 labeled rows of `dynamic_events`
  (4089 high = 0,2463; 8125 low = 0,4893). No number was chosen by
  looking at an engine metric (A5-bis).
- **openplay formations**: `formation_slots` is an ordered list of slots,
  **not** a coordinate. It gives the formation (who plays in which system), not
  block, width, depth or line height.
- **Metrica/symmetrica**: block width/depth and line height are **aggregate**
  measures (distance between the widest players, conv hull, block centre);
  PPDA and counter-press regains are analysis definitions with thresholds
  declared by the metric provider (5 s, 40 m, 60% of the pitch), not commands
  to the player.
- **What can be mapped**: only as **order of magnitude and cross-check** against
  `L0-match/balance/block.json` (47,3 m with the ball, 37,0 m without, shift 0,27)
  and the high/low pressure distinction as a **descriptive tendency**. The
  provider's labels do not replace the coach's intention nor the player's reading
  of the scene (DD-41, ADR-062, LUNA).
- **What CANNOT be mapped**: none of these sources produces a simulator
  `BlockHeight`/`BlockWidth` value. There is no declared formula converting
  `high_block`/`low_block`, a formation slot or a PPDA into block centimetres:
  converting them would mean inventing a number, not importing a measurement.
  The 20 A-League matches and the 2 Metrica matches do not cover Serie A and are
  not an L0 truth (DD-121).

## Tactical sources excluded or to be verified

- **TacSIm — TO BE VERIFIED, no source file imported**. Article: Wen, Wang,
  Wang, *TacSIm: A Dataset and Benchmark for Football Tactical Style Imitation*,
  CVPR 2026 pp. 20014-20023,
  https://openaccess.thecvf.com/content/CVPR2026/html/Wen_TacSIm_A_Dataset_and_Benchmark_for_Football_Tactical_Style_Imitation_CVPR_2026_paper.html
  and https://arxiv.org/abs/2603.25199. The arXiv HTML reports «License: CC BY 4.0»
  for **the article**, not for the data. The CVF «available at TacSIm» link is
  not a URL. The indicated dataset, https://huggingface.co/datasets/pengsc/TacSIm,
  has a card **with no `license` field**, with code examples containing the
  placeholder `YOUR_USERNAME/TacSIm`, and the API
  https://huggingface.co/api/datasets/pengsc/TacSIm/tree/main?recursive=true
  lists only `.gitattributes` e `README.md`: **no downloadable CSV**. The exact
  license of the data and actual availability are not verifiable; no file and
  no value was invented.
- **StatsBomb 360 — EXCLUDED**: no StatsBomb data, no source file.
  `research_notes/Fonti statistiche Serie A aggiornate/licenze_e_costi.md:11`
  says: «StatsBomb Open Data è gratuito ma **research-only**: il contratto
  vieta esplicitamente lo sfruttamento commerciale dei dati *e di qualsiasi
  analisi derivata*. È quindi incompatibile con un videogioco commerciale senza
  accordo separato»; line 35 adds: «il divieto 1.2.2 colpisce anche le
  **analisi derivate**, quindi l'uso in un simulatore commerciale richiede
  accordo, non assunto come "open data gratuito"». Literal clause of the
  User Agreement (8 September 2023), in that same file: «1.2.2.
  commercially exploit the data or any analysis derived from the use of the
  Service;». It is therefore cited only as excluded, not imported.

## What was not imported

- `serie-a-2017-18.json` (Wyscout 2017-18, CC BY 4.0) **stays where it was** and
  was not duplicated: it is the historical reference already present.
- StatsBomb (research-only) and Sofascore (restrictive ToS) are **not** imported
  for license reasons.
- openplay: omitted `stoppage_first_half_min` and `stoppage_second_half_min`, whose
  columns do not exist in `team_match_stats.parquet`. All other required columns
  are present in all 60 leagues/seasons.
- openplay_players: 10 of 12 seasons omitted for the 500 KB limit (see above);
  players under 900 minutes and those without a starting position omitted.
- football-data: only 2017-18 and 2025-26 imported; the other seasons were not
  downloaded. All 14 required columns are present in the CSVs, except `HF`/`AF`
  in F2 2017-18 (declared above).
- **Serie C**: not importable from football-data.co.uk. It requires football-data.org
  **ML Pack Light (€29/mese)** and an API key; without a key there are no data.
  No Serie C CSV was invented. **SUSPENDED / in sospeso**: not purchased, not
  imported, to be used only if needed in the future.
- **Other paid sources (API-Football, Opta, Sportradar)**: **SUSPENDED / in sospeso** —
  not purchased, not integrated, no data imported and no CSV invented; to be used
  only if needed in the future.
- `openfootball/football.json` covers Serie A/B but **results only** (no player
  or team statistics): it is not a source for these estimates.
- Sizes: `openplay.json` 198408 bytes, `football-data.json` 24852 bytes,
  `openplay_players.json` 294709 bytes (after the addition of `characteristics`).
  Each file is under 500 KB. Each dataset has `matches > 100`, finite and
  non-negative means and SDs.
- **SkillCorner**: the 40 raw CSVs (20 `phases_of_play` + 20 `dynamic_events`)
  were downloaded only to temp and are **not** in the repo; the JSON reports
  aggregations and the raw hashes. The README mentions 10 matches, the data
  present are 20: declared above, unresolved.
- **Metrica**: the tracking/event CSVs were **not** downloaded nor placed in
  the bundle: the data license is not declared and symmetrica itself does not
  redistribute them. Only the published aggregated values are cited as research.
- **openplay_formations**: the raw parquet (6,2 MB) is not in the repo; counts
  and definitions were imported from the file, **not** the `player_ids` and
  `formation_slots` lists row by row (that would need a much larger file and
  would not give coordinates). No formation was translated into a block.
- **TacSIm**: no file, no data, no number: Hugging Face repository without CSV
  and without declared license (detail in the dedicated section).
- **StatsBomb 360**: excluded for research-only license and prohibition on
  derived analyses (detail in the dedicated section).

## Mapping decisions (to read before comparing)

- Every value in `openplay.json` and `football-data.json` is **per match, both
  teams together**; the two team rows are summed, then mean and sample SD
  (`ddof=1`) rounded to 3 decimals are computed. Shoot-out kicks are excluded.
- `goals`: only `goals_for` is summed over the two rows. The requested sum of
  `goals_for + goals_against` over both rows counts each goal twice
  (5.353 against 2.676 in 2017-18); 2.676 is also the Wyscout and football-data
  value. The correction is in the `definition` field.
- `ground_duels` is a **non-equivalent proxy**: column `tackles` (tackle
  attempts), not generic ground duels.
- `yellow_cards` = `yellow_cards + second_yellows` e `red_cards` = `red_cards +
  second_yellows`: the two metrics **overlap** on the second yellow and must
  not be summed. `red_cards` alone counts only direct reds.
- `aerial_duels` = `aerials`, counted per player: summing the two teams counts
  both participants in the contest, while Wyscout halves the per-player count.
  Not comparable without this clarification.
- `crosses` include throw-ins and set pieces, Wyscout counts only open-play
  crosses; `interceptions` is an event tag, Wyscout counts every pass read and
  intercepted.
- Per-player estimates are **per 90 minutes**, so not directly comparable with
  the per-match totals of `openplay.json`: a midfielder makes ~47 passes/90
  (Serie A 2017-18) against the ~1011 passes/match of `openplay.json` (both
  teams together, ~506 per team).

## Derived characteristics for the squads

The `characteristics` block of `sources/openplay_players.json` contains
normalized 0..1 estimates of `finishing`, `game_reading`, `decision_making` and
`risk_management`, with the derivation formula written in
`characteristics_method.derivations`. They are **real observed data** to guide
squad compilation in L2: the attributes belong to the player and not to the
gesture or the manager (LUNA/FM). They are not simulator tuning values and do
not enter the L0 comparison (A5-bis). `explosive_force`, `maximal_force`,
`acceleration`, `max_speed`, `left_foot` and `right_foot` are **omitted and
declared**, because openplay does not publish speed, strength or foot
qualifiers: a characteristic without a source is not invented.

The file went from 192.566 to 243.517 bytes with the addition; it remains
under the declared 500 KB limit. The 10 seasons 2014-16, 2018-25 omitted for
size remain listed above.

## Removal

- To remove the source: delete `sources/openplay.json` e la sua riga in questo indice.
- To remove the source: delete `sources/openplay_players.json` e la sua riga in questo indice.
- To remove the source: delete `sources/openplay_formations.json` e la sua riga in questo indice.
- **openplay**: to completely remove the provider, **three** files
  (`openplay.json`, `openplay_players.json`, `openplay_formations.json`) and
  their three rows in this index must be deleted.
- To remove the source: delete `sources/football-data.json` e la sua riga in questo indice.
- To remove the source: delete `sources/skillcorner_opendata.json` e la sua riga in questo indice.
- To remove the source: delete `sources/metrica_symmetrica.json` e la sua riga in questo indice.
- TacSIm and StatsBomb 360 have no files to remove: to silence the notes, delete
  their respective entries in the section «Tactical sources excluded or to be
  verified».
