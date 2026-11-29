# Browser sources for the 22 metrics — Serie A 2026-27 as of 27/11/2026

Priority: **Sofascore**. Comparison with other sources is kept to the minimum necessary. Every datum below was verified by direct fetch on 27/11/2026; `[Fact]` = read in the source, `[Inference]` = my interpretation.

**Correction note.** An earlier version of these notes wrongly mapped "penalty goals" and "crosses" among the 22 metrics. The 22 rows compared by `ds-reference` are those of [L0-CALIBRATION.md](../../context/plans/L0-CALIBRATION.md): goals, own goals, shots, shots on target, **penalties (taken)**, passes, completed passes, aerial duels, ground duels, successful dribbles, fouls, yellows, reds, corners, throw-ins, **goal kicks**, free kicks, offsides, clearances, saves, stoppage 1st half, stoppage 2nd half. Crosses are collected but *not compared* (definitions not aligned) — [reference JSON](../../L0-match/reference/serie-a-2017-18.json); [Metric enum](../../tools/ds-reference/src/lib.rs).

## Q1. The Serie A 2026/2027 page and a matchday-12 match: which of the 22 metrics are really visible per single match?

### Takeaway
**[Fact]** The tournament page and the match page load (HTTP 200). **[Fact]** The endpoints feeding the match page expose all 22 metrics per team: 15 in `statistics` (with `ALL`/`1ST`/`2ND` split) and 7 in `incidents`/`event`; the real limitation is that they are **aggregate counts**, not event rows. **[Inference]** It is the most complete browser source found, but it is not an event-level source for passes, crosses, duels, throw-ins or clearances.

### Cited Findings
- **[Fact]** Tournament page: `https://www.sofascore.com/football/tournament/italy/serie-a/23` → 200, title "Serie A 2026/2027 table, schedule & stats". The API declares `uniqueTournament` id `23` and the `Serie A 26/27` season id `95836` — [Sofascore Serie A](https://www.sofascore.com/football/tournament/italy/serie-a/23); [seasons API](https://www.sofascore.com/api/v1/unique-tournament/23/seasons).
- **[Fact]** Matchday 12 has 10 finished matches (21–22/11/2026). Example used: **Juventus–Venezia 4-0**, event id `16285091`, 22/11/2026 11:30 UTC, `roundInfo.round = 12` — [event API](https://www.sofascore.com/api/v1/event/16285091); [match page](https://www.sofascore.com/football/match/venezia-juventus/MdbsNdb).
- **[Fact]** `statistics` has three periods (`ALL`, `1ST`, `2ND`) with 7 groups (Match overview, Shots, Attack, Passes, Duels, Defending, Goalkeeping); 15 keys of the statistics group cover 15 of the 22 metrics and are present in all three periods (the other 7 — goals, own goals, penalties, yellows, reds and the two stoppages — come from `incidents`/`event`) — [statistics API](https://www.sofascore.com/api/v1/event/16285091/statistics).
- **[Fact]** Mapping verified on Juventus–Venezia (values `home/away`, sum between teams in parentheses where useful for comparison with `ds-reference`, which counts both teams):

| Metric (22) | Sofascore key / event | JUV–VEN value |
|---|---|---|
| goals | incidents `goal` / score | 4 |
| own goals | `goal` + `incidentClass: ownGoal` | 0 (e.g. in matchday 12: Calvani 4' in [Milan–Frosinone](https://www.sofascore.com/api/v1/event/16285098/incidents)) |
| shots | `totalShotsOnGoal` | 12/13 (25) |
| shots on target | `shotsOnGoal` | 8/1 (9) |
| penalties (taken) | `goal|penalty` + `inGamePenalty|missed` + `shotmap.situation = penalty` | 1 (Kolo Muani 71') |
| passes | `passes` | 578/417 (995) |
| completed passes | `accuratePasses` | 507/347 (854) |
| aerial duels | `aerialDuelsPercentage` | 9/15 + 6/15 (15 contests) |
| ground duels | `groundDuelsPercentage` | 37/70 + 33/70 (70 contests) |
| successful dribbles | `dribblesPercentage` | 7/12 + 6/17 (13 successful) |
| fouls | `fouls` | 11/11 (22) |
| yellows | incidents `card|yellow` | 0 (e.g. 4 in [Bologna–Udinese](https://www.sofascore.com/api/v1/event/16285090/incidents)) |
| reds | incidents `card|red`, `card|yellowRed` | 0 (present elsewhere in the season, e.g. [Lazio–Cagliari](https://www.sofascore.com/api/v1/event/16285073/incidents)) |
| corners | `cornerKicks` | 5/2 (7) |
| throw-ins | `throwIns` | 19/26 (45) |
| goal kicks | `goalKicks` | 4/7 (11) |
| free kicks | `freeKicks` | 10/11 (21) |
| offsides | `offsides` | 2/1 (3) |
| clearances | `totalClearance` | 12/17 (29) |
| saves | `goalkeeperSaves` | 1/4 (5) |
| stoppage 1st half | `injuryTime` with `length` at 45', or `time.injuryTime1` | 1 min |
| stoppage 2nd half | `injuryTime` with `length` at 90', or `time.injuryTime2` | 3 min |

Value sources: [statistics](https://www.sofascore.com/api/v1/event/16285091/statistics), [incidents](https://www.sofascore.com/api/v1/event/16285091/incidents), [event/time](https://www.sofascore.com/api/v1/event/16285091), [shotmap](https://www.sofascore.com/api/v1/event/16285091/shotmap).
- **[Fact]** Crosses are not among the 22 compared but are visible: `accurateCross` = `4/14 (29%)` and `1/6 (17%)` in the same match — [statistics API](https://www.sofascore.com/api/v1/event/16285091/statistics).
- **[Fact]** The two stoppages are **not** `ballRecovery`: `ballRecovery` is the Defending group's "Recoveries" entry (50/40 in JUV–VEN), while stoppage minutes are `time.injuryTime1/2` and the `injuryTime` entries with `length` — [statistics](https://www.sofascore.com/api/v1/event/16285091/statistics); [incidents](https://www.sofascore.com/api/v1/event/16285091/incidents); [event](https://www.sofascore.com/api/v1/event/16285091).
- **[Fact]** The `inGamePenalty|missed` event distinguishes a missed penalty from a goal (Bologna–Monza, 81'); `varDecision|penaltyAwarded` and `varDecision|penaltyNotAwarded` are VAR decisions, not attempts (both in Parma–Bologna) — [incidents Bologna–Monza](https://www.sofascore.com/api/v1/event/16285066/incidents); [incidents Parma–Bologna](https://www.sofascore.com/api/v1/event/16285084/incidents).

### Inferences
- **[Inference]** For the L0 comparison, Sofascore covers 22/22 *per-match counts*, but "event with minute" coverage is real only for goals, cards, penalties, substitutions, stoppage time and shots (shotmap). The other 14 metrics remain team totals.
- **[Inference]** Do not add Sofascore's numbers to Wyscout's without a mapping: aerial duels (15 contests against 38.14 real), ground duels (70 against 182.6) and passes (995 against 887.7) have different definitions — [reference JSON](../../L0-match/reference/serie-a-2017-18.json).
- **[Inference]** "Stoppage 1st/2nd half" must be read as minutes (the project measures `stoppage_first_half_min` / `stoppage_second_half_min`), not as possession recoveries — [L0-CALIBRATION](../../context/plans/L0-CALIBRATION.md).
- **[Inference]** The name `totalShotsOnGoal` is misleading: the UI label is "Total shots" and the on-target subset is `shotsOnGoal` — [statistics API](https://www.sofascore.com/api/v1/event/16285091/statistics); [locale_labels](https://www.sofascore.com/static/locales/messages.en.fbc91c1b1873.js).

### Gaps
- Pages are client-rendered: the match's initial HTML does not contain the statistics labels (verified: "Ball possession", "Aerial duels", "Clearances" absent in the source); verification is therefore on the endpoint the page consumes, not on a screenshot of the "Statistics" tab.
- No single endpoint gives "penalties taken" as a number: it must be reconstructed from incidents + shotmap.
- Not verified whether the page's "Statistics" tab also shows 1st/2nd-half values for every entry (the API gives them; the UI was not visually inspected).

## Q2. Statistics per team/player and minute/event timeline?

### Takeaway
**[Fact]** Aggregate statistics are per team; a per-player statistics block exists inside `lineups`, but it is incomplete (no cards, corners, throw-ins, possession recoveries per player). **[Fact]** The "timeline" consists of `incidents` (minute + period) and `shotmap` (minute + `timeSeconds`); there is no feed of all match events.

### Cited Findings
- **[Fact]** `lineups` has 71 keys per player: `totalPass`, `accuratePass`, `totalCross`, `accurateCross`, `aerialWon/Lost`, `duelWon/Lost`, `totalContest/wonContest`, `goals`, `ownGoals`, `totalClearance`, `ballRecovery`, `fouls`, `totalOffside`, `saves`, `minutesPlayed`, `rating`, xG-like (`keeperSaveValue`), etc. Missing: `yellowCards`, `redCards`, `cornerKicks`, `throwIns`, `freeKicks`, `goalKicks` and an explicit count of successful dribbles — [lineups API](https://www.sofascore.com/api/v1/event/16285091/lineups).
- **[Fact]** `incidents` gives `time`, `addedTime`, `reversedPeriodTime`, `incidentType`, `incidentClass`, `reason`, `player`, `isHome`; examples: "Foul" yellow at 49' in AC Milan–Inter (matchday 10), `card|yellowRed` in Lazio–Cagliari, `injuryTime` with `length` — [incidents AC Milan–Inter](https://www.sofascore.com/api/v1/event/16285075/incidents); [incidents Lazio–Cagliari](https://www.sofascore.com/api/v1/event/16285073/incidents).
- **[Fact]** `shotmap` gives 26 shots for AC Milan–Inter with `time`, `addedTime`, `timeSeconds`, `periodTimeSeconds`, `situation`, `goalMouthLocation`, `xg`; for Juventus–Venezia Randal Kolo Muani's scored penalty at 71' has `situation: "penalty"` and `goalType: "penalty"` — [shotmap 16285075](https://www.sofascore.com/api/v1/event/16285075/shotmap); [shotmap 16285091](https://www.sofascore.com/api/v1/event/16285091/shotmap).
- **[Fact]** Calvani's own goal includes `footballPassingNetworkAction` with 7 preceding passing actions (with `eventType`, `time`, coordinates) — so a partial chronicle, only linked to the goal — [incidents Milan–Frosinone](https://www.sofascore.com/api/v1/event/16285098/incidents).
- **[Fact]** The site's JavaScript bundle calls `/event/${id}/lineups`, `/statistics`, `/incidents`, `/shotmap`, `/graph`, `/best-players`; my probes of `/timeline`, `/events`, `/player-statistics`, `/statistics/events` returned 404 — [match page](https://www.sofascore.com/football/match/venezia-juventus/MdbsNdb); [incidents API](https://www.sofascore.com/api/v1/event/16285091/incidents).

### Inferences
- **[Inference]** The local reader needs `eventId/subEventId/tag/period/time`: Sofascore gives `time`/`period` for incidents and shots, but **`eventId` and `subEventId` are from its own dataset, not the Wyscout dump**; the vocabulary (`ownGoal`, `penalty`, `yellowRed`) is a mapping, not a proven equivalence of definitions.
- **[Inference]** The player level can supplement team totals, but does not replace an event-level feed: for the 22 metrics the team aggregate is still needed.

### Gaps
- No verified endpoint giving all of a match's passes with minute and player (outside the networks).
- Not verified whether Sofascore Pro shows richer timelines: the public page does not expose them in the probed endpoints.
- It was not possible to inspect the UI in a JS-enabled browser (no browser tool available in this session).

## Q3. Internal API: documentation, keyless access, Terms of Use and definitions?

### Takeaway
**[Fact]** The `/api/v1/...` endpoints work without a key from a browser context, but **I found no official documentation**: they are not declared public APIs. **[Fact]** The Terms expressly forbid scraping, aggregation, embedding, reproduction and reuse of the database without consent, and automated requests overloading the servers. **[Fact]** There is no definitions glossary: only labels. **[Inference]** For local research the data is handy; for a third-party product consent or another source is needed.

### Cited Findings
- **[Fact]** Keyless endpoints, HTTP 200: [seasons](https://www.sofascore.com/api/v1/unique-tournament/23/seasons), [events](https://www.sofascore.com/api/v1/unique-tournament/23/season/95836/events/last/0), [statistics](https://www.sofascore.com/api/v1/event/16285091/statistics), [incidents](https://www.sofascore.com/api/v1/event/16285091/incidents). **[Fact]** With `curl` from a shell the response is 403 Varnish `{"error":{"code":403,"reason":"Forbidden"}}`; with `fetch` from the runtime/browser it is 200 — access is not uniform by client.
- **[Fact]** No documentation found: `/api/v1` → HTML 404, `/api/v1/swagger.json` → JSON 404, `/api/v1/docs` → JSON 404, `developer.sofascore.com` → DNS failure — [API root](https://www.sofascore.com/api/v1); [swagger](https://www.sofascore.com/api/v1/swagger.json); [docs](https://www.sofascore.com/api/v1/docs). **[Fact]** URLs were discovered by reading the site's JS bundle (§Q2), not from documentation.
- **[Fact — textual, art. 2.9 "Unauthorised interference"]** *"Overloading Sofascore's servers with automated requests or assisting others in doing so is strictly prohibited. Modifying, disassembling or reverse engineering the website is not permitted unless permitted by law. Using website content by embedding, aggregating, scraping or reproducing it without express consent is prohibited, unless permitted by law."* — [Sofascore Terms & Conditions](https://www.sofascore.com/terms-and-conditions); [dynamically loaded texts](https://www.sofascore.com/_next/static/chunks/66834.d2b5cd218b4b812a.js).
- **[Fact — textual, art. 2.8 "Database protection"]** *"The materials within the Platform's database ("Database Content") are protected by a sui generis right granted to the database maker. Without prior written agreement with Sofascore, Database Content may be lawfully used only to the extent permitted by law. In particular, no extraction (copying) or re-utilisation (making available to the public) of Database Content, or of a substantial part thereof, is permitted without Sofascore's express consent."* — [Terms](https://www.sofascore.com/terms-and-conditions); [bundle](https://www.sofascore.com/_next/static/chunks/66834.d2b5cd218b4b812a.js).
- **[Fact — textual, art. 2.6 "Intellectual property"]** *"In particular, reproduction (copying) of Copyright Content for direct or indirect economic gain, as well as its distribution, rental, display or communication to the public (including online communication), is prohibited without Sofascore's express consent."* — [Terms](https://www.sofascore.com/terms-and-conditions); [bundle](https://www.sofascore.com/_next/static/chunks/66834.d2b5cd218b4b812a.js).
- **[Fact — textual, art. 2.2]** *"The results and statistical data displayed on the Platform originate from various independent sources (third parties), internal efforts or official applications. Sofascore strives to keep the content on the Platform up to date and accurate but cannot guarantee its absolute accuracy. The User is advised to verify information from the Platform against original and alternative sources."* — [Terms](https://www.sofascore.com/terms-and-conditions); [bundle](https://www.sofascore.com/_next/static/chunks/66834.d2b5cd218b4b812a.js).
- **[Fact — textual, art. 1.1]** *"By accessing or using the Platform, the User agrees to be bound by these Terms, regardless of whether the User is a registered or unregistered user."* The page also says *"These Terms were last updated on: {publish_date}."*, but in the bundle the `{publish_date}` placeholder is unresolved and the initial HTML contains no date: the actual date was not verified — [Terms](https://www.sofascore.com/terms-and-conditions); [page bundle](https://www.sofascore.com/_next/static/chunks/pages/terms-and-conditions-3c765062ad6ee81c.js); [texts bundle](https://www.sofascore.com/_next/static/chunks/66834.d2b5cd218b4b812a.js).
- **[Fact]** `robots.txt` disallows everything to `Bytespider`, forbids the 2017–2025 seasons and table pages, but **has no rule for `/api/`** — [robots.txt](https://www.sofascore.com/robots.txt).
- **[Fact]** No glossary: `/glossary`, `/football/glossary`, `/football/statistics`, `/statistics`, `/football/statistics-definitions` → 404. The local bundle contains only labels (`football_aerial_duels = "Aerial duels"`, `football_dribbles = "Dribbles"`, `penaltiesTaken = "Penalties taken"`, `football_goal_kicks = "Goal kicks"`, `football_recoveries = "Recoveries"`), without definitions — [glossary 404](https://www.sofascore.com/glossary); [locale labels](https://www.sofascore.com/static/locales/messages.en.fbc91c1b1873.js).

### Inferences
- **[Inference]** "Keyless" is a technical fact, not a licence: art. 2.9 forbids scraping/aggregation without consent and art. 2.8 forbids extraction/reuse of the database; using these numbers in a third-party product requires a written agreement (or switching to a source with an explicit licence).
- **[Inference]** The lack of a glossary means comparison with Wyscout remains the only way to define units; in particular `ballRecovery` (Sofascore) is not stoppage time, and `aerialDuelsPercentage` counts contests different from Wyscout's.
- **[Inference]** The 403 with `curl` and 200 with `fetch` indicate an edge-side, client-sensitive filter: automated access is not reliable even technically.

### Gaps
- Not verified whether Sofascore sells a data licence (the corporate site exposes no readable pricing in the pages tried).
- Not verified the full Italian text of the Terms; the quotations are from the bundle's English version.
- No official API documentation found: the keys used here are deduced from bundles and payloads, so they may change without notice.

## Q4. Minimal comparison with other sources and freshness

### Takeaway
**[Fact]** No other verified source covers 22/22; WhoScored and FBref have usage limits/blocks, football-data covers ~13 columns, Understat is offline. **[Fact]** As of 27/11 the last closed round is 23/11 and the 27/11 match has not started: temporal consistency, not delay.

### Cited Findings
- **[Fact]** Sofascore season `95836`: 120 events, last finished 23/11/2026; first subsequent event `Venezia–Bologna` 27/11 19:45 UTC, `Not started` — [events](https://www.sofascore.com/api/v1/unique-tournament/23/season/95836/events/last/0); [next](https://www.sofascore.com/api/v1/unique-tournament/23/season/95836/events/next/0).
- **[Fact]** ESPN has the `2026-27 Italian Serie A` season and team statistics (fouls, cards, offsides, corners, saves, shots, penalties, passes, crosses, tackles, interceptions, clearances), but no aerial duels, ground duels, dribbles, throw-ins, free kicks and recoveries — [ESPN summary](https://site.api.espn.com/apis/site/v2/sports/soccer/ITA.1/summary?event=401875002); [scoreboard](https://site.api.espn.com/apis/site/v2/sports/soccer/ITA.1/scoreboard?dates=20261101).
- **[Fact]** football-data.co.uk (updated 27/11/26) gives CSVs with `HxG, AxG, HS, AS, HST, AST, HF, AF, HC, AC, HY, AY, HR, AR` and FT/HT results; it does not give passes, crosses, duels, throw-ins, free kicks, offsides, clearances, saves, penalties, own goals as columns — [Italia](https://football-data.co.uk/italym.php); [CSV I1 2627](https://football-data.co.uk/mmz4281/2627/I1.csv).
- **[Fact]** WhoScored has a 2026/27 Serie A page and a public glossary, but the match page answers 403 to fetch and the Terms forbid copying/downloading/reproducing/transmitting statistics without a licence — [WhoScored Serie A](https://www.whoscored.com/regions/108/tournaments/5/seasons/11126/stages/25518/show/italy-serie-a-2026-2027); [glossary](https://www.whoscored.com/glossary); [ToS](https://www.whoscored.com/termsofuse).
- **[Fact]** FBref 403; Sports Reference announced on 20/01/2026 the removal of advanced data after the provider's access ended; BeSoccer 406, Playmakerstats 403, Statbunker 404, Understat offline — [FBref](https://fbref.com/en/comps/11/Serie-A-Stats); [SR blog](https://www.sports-reference.com/blog/2026/01/fbref-stathead-data-update/); [Understat](https://understat.com/).
- **[Fact]** URLs not to reuse: WhoScored `/Regions/74/Tournaments/22/Italy-Serie-A` redirects to Ligue 1; Sofascore `/football/competition/serie-a/23` → 404 (correct path `/football/tournament/italy/serie-a/23`) — [wrong WhoScored](https://www.whoscored.com/Regions/74/Tournaments/22/Italy-Serie-A); [wrong Sofascore](https://www.sofascore.com/football/competition/serie-a/23).

### Inferences
- **[Inference]** For L0 calibration: use Sofascore for freshness and per-match/per-half counts; keep the raw Wyscout as the definition reference; ESPN and football-data only as partial cross-checks.
- **[Inference]** No verified free browser source provides complete match events (passes, duels, clearances with minute): an event-level reader needs tracking or a paid platform.

### Gaps
- Automated web search unavailable (HTTP 402 on all queries): verification was done with direct fetch and a few Bing queries; there may be an unfound source.
- Not verified whether Understat will come back online, nor whether a Lega Serie A page exists with per-match statistics readable without an account.
