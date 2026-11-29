# Up-to-date Serie A statistical sources: event-level and aggregate data (as of 27 November 2026)

Verification performed on 27/11/2026. Labels: **[VERIFIED]** = read directly on the cited source (or, where indicated, only in the search snippet); **[INFERENCE]** = my inference, not the source's claim. The internal web-search tool answered HTTP 402, so searches were made with DuckDuckGo Lite and pages verified by direct fetch. Failed fetches are explicitly flagged.

## 1. Is there an event-level source (positions, tags, timestamps) for Serie A 2026-27 with an acceptable licence for a game?

### Takeaway
**[VERIFIED]** I found no *open* event-level source for Serie A 2026-27. Event-level sources with coordinates and tags (Wyscout, Opta/Stats Perform, StatsBomb) are commercial products with a licence to negotiate; StatsBomb open data stops at 2023/24 and contains no recent men's Serie A; Understat was unreachable on 27/11/2026.

### Cited Findings
- **[VERIFIED]** StatsBomb open data distributes JSON exported from the StatsBomb Data API: `competitions.json`, `matches/`, `events/`, `lineups/`, `three-sixty/` and documentation in `doc/` — [Source](https://github.com/hudl/open-data)
- **[VERIFIED]** In `competitions.json` men's Serie A (competition_id 12) has only `2015/2016` (season_id 27) and `1986/1987` (season_id 86); Serie A Women has `2023/2024`; the most recent season present is `2023/2024` — [Source](https://raw.githubusercontent.com/statsbomb/open-data/master/data/competitions.json)
- **[VERIFIED]** The open-data repo's latest commit is 2026-09-07, so the dataset is maintained but does not contain 2026-27 — [Source](https://api.github.com/repos/hudl/open-data/commits/master)
- **[VERIFIED]** StatsBomb open data's terms ask for source attribution and use of the logo when publishing research/analysis based on the data; a `LICENSE.pdf` exists in the repo — [Source](https://github.com/hudl/open-data)
- **[VERIFIED]** Wyscout publishes a glossary describing "the current state of the Wyscout data model, used across the Wyscout Platform, reports and the API", with events, API tags and metrics — [Source](https://dataglossary.wyscout.com/)
- **[VERIFIED]** Wyscout product documentation (GitHub mirror of the official README, which points to `footballdata.wyscout.com/resources/`) defines event coordinates as **(x,y) in percentage**, x=0% goal to defend and x=100% goal to attack — [Source](https://raw.githubusercontent.com/mbochicchio/wyscout-openapi/main/README.md)
- **[VERIFIED]** The official API documentation is `https://apidocs.wyscout.com/` (JS page, minimal text via fetch) and Hudl's support page indicates the OpenAPI specification can be downloaded — [Source](https://apidocs.wyscout.com/); [Source](https://support.hudl.com/s/article/wyscout-api?topic=Scouting_and_Transfer)
- **[VERIFIED]** Unofficial but declared-extracted mirror of apidocs.wyscout.com's OpenAPI: v3 has 46 endpoints, v4 50; the events endpoint is `GET /matches/{wyId}/events` with `details=tag` and `exclude=...positions...`; v4 adds tracking, physical and direction data — [Source](https://raw.githubusercontent.com/withqwerty/football-docs/main/docs/wyscout/api-endpoints.md)
- **[VERIFIED]** Wyscout is a paid Hudl product ("world's biggest football library", 1000+ competitions); the terms of use are a subscription contract — [Source](https://www.hudl.com/en_gb/products/wyscout); [Source](https://static.hudl.com/craft/legal/Wyscout-Platform-Individual-Terms-and-Conditions_2023-08-21.pdf?mtime=20230821115836)
- **[VERIFIED via snippet only]** Opta/Stats Perform publishes "Opta Event Definitions" and declares globally consistent definitions; the page is protected (403 on fetch) — [Source](https://www.statsperform.com/opta-event-definitions/)
- **[VERIFIED]** Understat is unusable: `/League/Serie-A/2025` and the home answer with the "We will come back soon" page — [Source](https://understat.com/League/Serie-A/2025); [Source](https://understat.com/)
- **[VERIFIED]** `openfootball/football.json` has a `2026-27` folder, but `it.1.json` contains only `round`, `date`, `time`, `team1`, `team2`, `score.ht`, `score.ft` — no event, coordinate or statistic — [Source](https://raw.githubusercontent.com/openfootball/football.json/master/2026-27/it.1.json); CC0 1.0 licence — [Source](https://raw.githubusercontent.com/openfootball/football.json/master/LICENSE.md)

### Inferences
- **[INFERENCE]** The only option preserving the current dump's schema *identically* (eventId/subEventId/tag/positions) is the licensed Wyscout API: endpoints and coordinate conventions are documented and coincide with the historical report's. Opta and commercial StatsBomb would give event-level, but with a different schema and therefore a converter.
- **[INFERENCE]** "Acceptable licence for use in a game" cannot be demonstrated for commercial sources without reading the contract: public documentation discusses subscription/terms, not the right of redistribution in a product.
- **[INFERENCE]** The verifiable free and open sources today (StatsBomb open, openfootball) cannot update the comparison to 2026-27.

### Gaps
- Which Wyscout events/tags are actually available for Serie A 2026-27 (needs account/API key); no verified public source.
- Whether Opta or commercial StatsBomb cover Serie A 2026-27 and under which licence terms for a video game.
- Last season covered by Understat: the site is down, so unverifiable; no date is assumed.
- API-Football and Sofascore failed via fetch (403); endpoint documentation known only from search snippets.

## 2. Which sources give only aggregate statistics and which give events with coordinates? How up-to-date are they?

### Takeaway
**[VERIFIED]** Event-level with coordinates: Wyscout, Opta, StatsBomb (all commercial for the present). Aggregates: Sportmonks, API-Football, Sofascore, FBref, football-data.co.uk. **football-data.co.uk has a free CSV with 120 Serie A 2026-27 matches up to 23/11/2026**, but only 7 of the game's 22 metrics.

### Cited Findings
| Source | Level | Coordinates | Verified update | Licence | Source |
|---|---|---|---|---|---|
| Wyscout (Hudl) | event-level + tags | yes, (x,y) % | current API v3/v4; 1000+ competitions, 2026-27 unverifiable without account | commercial | [Source](https://apidocs.wyscout.com/); [Source](https://raw.githubusercontent.com/mbochicchio/wyscout-openapi/main/README.md); [Source](https://www.hudl.com/en_gb/products/wyscout) |
| Opta / Stats Perform | event-level | dedicated event documentation | current product, 3900+ competitions (snippet only) | commercial | [Source](https://www.statsperform.com/products/opta-data/); [Source](https://www.statsperform.com/opta-event-definitions/) |
| StatsBomb open data | event-level + 360 | yes | max 2023/24; men's Serie A only 2015/16 and 1986/87 | open with attribution | [Source](https://github.com/hudl/open-data); [Source](https://raw.githubusercontent.com/statsbomb/open-data/master/data/competitions.json) |
| Commercial StatsBomb | event-level | yes | active product; 2026-27 unverified | commercial | [Source](https://www.statsbomb.com/football-data/) |
| Sportmonks API 3.0 | aggregates + event timeline | **no** on events: "No location data on events"; `ballCoordinates` is unattributed ball position | current API; match/team/player stats in all plans, xG/Pressure Index add-on | commercial | [Source](https://docs.sportmonks.com/v3/tutorials-and-guides/tutorials/includes/events); [Source](https://docs.sportmonks.com/v3/tutorials-and-guides/tutorials/statistics/fixture-statistics) |
| API-Football | aggregates + `events` endpoint | unverified | documentation lists Fixtures, Events, statistics; fetch 403 | commercial | [Source](https://www.api-football.com/documentation-v3) |
| Sofascore | aggregates (table, results, statistics, top scorers) | undocumented | **2026/2027** Serie A page verified | unofficial site/API | [Source](https://www.sofascore.com/football/tournament/italy/serie-a/23) |
| FBref | aggregates | no event-level | 2025-2026 page exists (Cloudflare 403); advanced metrics removed January 2026 | free but without advanced Opta feed | [Source](https://fbref.com/en/comps/11/2025-2026/2025-2026-Serie-A-M-Stats); [Source](https://www.sports-reference.com/blog/2026/01/fbref-stathead-data-update/) |
| football-data.co.uk | aggregate CSV per match | no | `mmz4281/2627/I1.csv`: 120 rows, 40 dates, from 22/08/2026 to **23/11/2026**, all with compiled statistics | free | [Source](https://www.football-data.co.uk/mmz4281/2627/I1.csv); [Source](https://www.football-data.co.uk/) |
| openfootball/football.json | results | no | 2026-27 folder present | CC0 | [Source](https://raw.githubusercontent.com/openfootball/football.json/master/2026-27/it.1.json) |
| Understat | shots/xG with coordinates (historically) | yes for shots | site down 27/11/2026 | free, undocumented | [Source](https://understat.com/) |

- **[VERIFIED]** football-data.co.uk's CSV columns are: `FTHG, FTAG, HTHG, HTAG, HxG, AxG, HS, AS, HST, AST, HF, AF, HC, AC, HY, AY, HR, AR` (plus betting odds): covers goals, shots, shots on target, fouls, corners, yellows, reds and xG — [Source](https://www.football-data.co.uk/mmz4281/2627/I1.csv)
- **[VERIFIED via snippet only]** Sports-Reference announced that the provider of advanced football data ended access and requested deletion of data from FBref in January 2026; the New York Times Athletic links the interruption to Stats Perform/Opta — [Source](https://www.sports-reference.com/blog/2026/01/fbref-stathead-data-update/); [Source](https://www.nytimes.com/athletic/7002196/2026/01/28/fbref-opta-football-data-soccer-analytics/)

### Inferences
- **[INFERENCE]** Only commercial Wyscout/Opta/StatsBomb preserve events + coordinates; Sportmonks explicitly excludes player-attributed coordinates and API-Football/Sofascore do not document them.
- **[INFERENCE]** football-data.co.uk's CSV is the most immediate free current source, but covers 7/22 metrics: goals, shots, shots on target, fouls, yellows, reds, corners. Missing: own goals, passes/accuracy, crosses, duels, dribbles, throw-ins, free kicks, offsides, clearances, saves, recoveries per half and penalty goals.
- **[INFERENCE]** FBref is no longer a reliable substitute for advanced Opta data for 2026-27, even if the historical 2025-26 page exists.

### Gaps
- API-Football: exact fields of the `events` endpoint and presence/absence of coordinates (documentation 403).
- Sofascore: whether it exposes events with position; API blocked 403 from this environment.
- Verification of an alternative open event-level source not in the suggested list (no credible 2026-27 leads found).

## 3. Are the combined metric definitions comparable with Wyscout? Is there documentation?

### Takeaway
**[VERIFIED]** Wyscout documents every event with eventId/subEventId/tag and counting rules: these are specific rules, not universal. **[INFERENCE]** 1:1 comparison with other sources is not automatic: each metric must be mapped with an explicit decision, and Wyscout's documentation is declaredly about the *current* state of the model, not 2017-18's.

### Cited Findings
- Complete inventory of Wyscout glossary events not yet considered (with source and verification status): [`glossario_wyscout_eventi.md`](glossario_wyscout_eventi.md). Its verified definitions of `Dribble`, `Offensive duel` and `Pressing duel` are the basis of DD-118.
- **[VERIFIED]** `Pass`: eventId 8, subEventId 85. Cross, head pass, hand pass, smart pass and long pass are included in passing statistics; **goal kick, corner kick, free kick cross and throw-in are not included**. `Successful` = tag 1801 (next touch by a teammate); pass accuracy = % of completed passes — [Source](https://dataglossary.wyscout.com/pass/)
- **[VERIFIED]** `Aerial duel`: eventId 1, subEventId 10, subtype of Duel; won by whoever touches first (tag 703 win / 701 loss), also if a foul is suffered; metric "Aerial duels won (%)" — [Source](https://dataglossary.wyscout.com/aerial_duel/)
- **[VERIFIED]** `Offensive duel`: outcome with a dedicated algorithm and tags 703/701/702 (clearly won/lost/neutral); the definition explicitly lists the cases in which the attacker wins the duel — [Source](https://dataglossary.wyscout.com/offensive_duel/)
- **[VERIFIED]** `Save`: subtype of "Shot against (Save attempt)"; it is "a successful attempt from the goalkeeper to prevent a shot from being scored", with xG and xCG attributes — [Source](https://dataglossary.wyscout.com/save/)
- **[VERIFIED]** `Recovery`: point where possession restarts; **restarts after ball out or foul are not counted**; typically duels (44%) and interceptions (16%) — [Source](https://dataglossary.wyscout.com/recovery/)
- **[VERIFIED]** `Cross`, `Corner kick`, `Throw in`, `Penalty kick`, `Own goal`, `Offside`, `Yellow card`, `Red card`, `Foul`, `Clearance` are separate glossary entries — [Source](https://dataglossary.wyscout.com/)
- **[VERIFIED]** Sportmonks declares match statistics with "shots, possession, passes, etc." in all plans and xG/Pressure Index as a separate add-on — [Source](https://docs.sportmonks.com/v3/tutorials-and-guides/tutorials/statistics/fixture-statistics)
- **[VERIFIED]** Opta has dedicated documentation of event definitions, with independent post-match review (snippet only: page 403 on fetch) — [Source](https://www.statsperform.com/opta-event-definitions/)
- **[VERIFIED via snippet only]** FBref removed the provider's advanced metrics in January 2026 — [Source](https://www.sports-reference.com/blog/2026/01/fbref-stathead-data-update/)

### Inferences
- **[INFERENCE]** The concrete risk is not only the file format, but semantics: Wyscout's "accurate passes" uses the teammate's next touch and excludes restarts; a provider counting throw-ins/corners too produces non-comparable numbers without a DD.
- **[INFERENCE]** "Saves" is a subset of "save attempt": whoever provides only "saves" or only "shots on target" is not automatically equivalent to Wyscout's count.
- **[INFERENCE]** "Aerial duels won" and "ground duels won" use distinct Wyscout rules (first touch vs algorithm on the next action); generic aggregates like "duels won" do not distinguish the two populations.
- **[INFERENCE]** "Recovery 1st/2nd half" requires the event's period: the free CSV does not give it; you need an event-level feed or a source splitting statistics by half.

### Gaps
- Point-by-point Wyscout 2017-18 vs Wyscout 2026-27: the glossary describes the current state, it does not guarantee the rules are identical to the historical dump's.
- Official API-Football/Sofascore/FBref definitions after 2026 not retrieved (403/JS).
- No verified source gives aggregate metrics for "recoveries per half", "clearances" and "penalty goals" in 2026-27.

## 4. What is the minimal path from the 2017-18 report to a current source without rewriting the engine?

### Takeaway
**[VERIFIED]** Three documented paths: (A) licensed Wyscout API → event-level JSON in the same schema; (B) free aggregate CSV → only 7 metrics, partial comparison; (C) open data → do not cover the season. **[INFERENCE]** A is the only one not touching the event-level reader; B requires a new aggregate report format, not an engine rewrite.

### Cited Findings
- **[VERIFIED]** Wyscout's events endpoint `GET /matches/{wyId}/events`, with `details=tag` and the option to exclude `positions`; JSON response; HTTP Basic auth — [Source](https://raw.githubusercontent.com/withqwerty/football-docs/main/docs/wyscout/api-endpoints.md); [Source](https://apidocs.wyscout.com/)
- **[VERIFIED]** Wyscout coordinate convention: (x,y) percentage, x=0 goal defended, x=100 goal attacked — [Source](https://raw.githubusercontent.com/mbochicchio/wyscout-openapi/main/README.md)
- **[VERIFIED]** StatsBomb open data is already organised as separate `events/<match_id>.json` per match, with `matches/` and `competitions.json` — [Source](https://github.com/hudl/open-data)
- **[VERIFIED]** football-data.co.uk offers per-season CSV at predictable URL `mmz4281/2627/I1.csv`, updated to 23/11/2026 (120 matches) — [Source](https://www.football-data.co.uk/mmz4281/2627/I1.csv)
- **[VERIFIED]** openfootball 2026-27 is downloadable as a single results JSON with CC0 licence — [Source](https://raw.githubusercontent.com/openfootball/football.json/master/2026-27/it.1.json); [Source](https://raw.githubusercontent.com/openfootball/football.json/master/LICENSE.md)
- **[VERIFIED]** Wyscout's glossary defines the tags of the metrics used by the game (1801 completed pass, 703/701 duels, 1801/1802 crosses, etc.) — [Source](https://dataglossary.wyscout.com/)

### Inferences
- **[INFERENCE] Path A (no engine rewrite):** get each 2026-27 match's `GET /matches/{wyId}/events` JSON with `details=tag`, save it in the same shape as the local dump (eventId, subEventId, tag, positions, timestamp) and use the existing reader. Golden, seeds and `ds-reference` measures still need redoing, plus a DD if the current glossary's rules differ from 2017-18.
- **[INFERENCE] Path B (partial comparison, zero events):** download `I1.csv` after each matchday and build an aggregate report with the 7 direct metrics; keep the 2017-18 dump for the full 22 metrics. An explicit DD is needed on the fact that the two reports do not measure the same set; do not tune by looking at the metric (A5-bis).
- **[INFERENCE] Path C (to discard for 2026-27):** StatsBomb open data and openfootball contain no statistics for the target season; Understat is offline.
- **[INFERENCE]** If Opta/Sportmonks/API-Football is chosen instead of Wyscout, the engine must be adapted: schemas and definitions do not coincide (Sportmonks explicitly declares no coordinates on events).

### Gaps
- Not verified whether the local reader requires exactly Wyscout v3 schema or tolerates v4; field comparison with a real 2026-27 event needed.
- Not verified Wyscout API costs, call limits and rights of use in a game; a decision for the maintainer.
- Not verified whether football-data.co.uk's CSV keeps updating after 23/11/2026 at the same cadence (the home says "Updated: 27/11/26").
