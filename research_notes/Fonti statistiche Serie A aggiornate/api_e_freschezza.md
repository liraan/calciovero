# API sources for up-to-date Serie A statistics (read 27/11/2026)

## What is the last Serie A matchday played as of 27/11/2026?

### Takeaway
The last **fully played** matchday is the **12th**, held between 21 and 23 November 2026; the 13th matchday is already scheduled but had not yet started at the time of reading.

### Cited Findings
- Sofascore's 26/27 season endpoint (`uniqueTournament` 23, `season` 95836) returns ten `finished` matches for round 12, from 21/11/2026 (Como–Cagliari 2-0) to 23/11/2026 (Monza–Fiorentina 3-0) — [Sofascore, matchday 12](https://www.sofascore.com/api/v1/unique-tournament/23/season/95836/events/round/12).
- The first subsequent event is Venezia–Bologna on 27/11/2026 at 19:45, round 13, with status `notstarted`; the other `next` events are on 28–30 November — [Sofascore, next events](https://www.sofascore.com/api/v1/unique-tournament/23/season/95836/events/next/0).
- The season page reports "All statistics correct as of 23 November 2026", table and results "Updated to match(es) played on 23 November 2026", 120 matches and 379 goals (3.16 per match), with 12 matches played per team — [Wikipedia, 2026–27 Serie A](https://en.wikipedia.org/wiki/2026%E2%80%9327_Serie_A).
- The official site publishes on 27 November 2026 an article titled "Tra speranze e incroci pericolosi: spazio alla 13ª giornata" and exposes the sections Calendar and Results, Standings and Statistics — [Lega Serie A](https://www.legaseriea.it/serie-a).

### Inferences
- For a "per played matchday" calibration the correct cut-off is the end of matchday 12 (23/11/2026); using the 13th would mix in unplayed matches.
- The official source and Wikipedia agree on freshness at 23 November; Sofascore gives match details and the matchday number.

### Gaps
- I found no official Lega page with an explicit "12ª giornata" label readable without JavaScript: the calendar URL returns only navigation in my fetch — [Lega Serie A, calendar](https://www.legaseriea.it/serie-a/calendario-risultati).
- The exact reading time is unknown: if the read happens after 19:45 on 27/11, Venezia–Bologna may have started or finished.

## Which APIs/services cover Serie A, with which statistics, latency, format and plan?

### Takeaway
The verifiable options are: **football-data.org** (the only one with Serie A explicit in the free plan and public prices), **Sportradar** (declared official coverage for Serie A, but prices on contact), **Stats Perform/Opta** (premium product, no public price), **Sofascore** (unofficial public JSON), plus unofficial **FotMob** with legal warnings; **API-Football/RapidAPI** is not verifiable from my readings.

### Cited Findings
- football-data.org: the Free plan (€0/month) includes 12 competitions including Serie A, "Scores delayed", fixtures, schedule, league table, 10 calls/minute; "Free w/ Livescores" is €12/month with 20 calls/minute; Standard €49/month (30 competitions, 60/minute) and Advanced €99/month (50 competitions, 100/minute) — [football-data.org pricing](https://www.football-data.org/pricing), [throttling policy](https://docs.football-data.org/general/v4/policies.html).
- The Statistic Add-On (€15/month) covers corners, free kicks, goal kicks, offsides, fouls, possession, saves, throw-ins, shots in/out and cards; the Stats Pro Add-On (€30/month) adds xG, xA, xGOT, passes, shots, duels, tackles, crosses and interceptions — [football-data.org pricing](https://www.football-data.org/pricing).
- The coverage page lists "Italy Serie A LEAGUE" and also Serie B, Coppa Italia, Supercoppa and Serie C groups A/B/C; the "ML Pack Light" plan (€29/month) declares 10 seasons of history and 20 calls/minute — [Coverage](https://www.football-data.org/coverage), [Pricing](https://www.football-data.org/pricing).
- Sofascore exposes JSON without a key: the Serie A ID is 23 (search "Serie A", Italy category) and the 26/27 season has ID 95836; match statistics include xG, possession, shots, saves, passes, duels and rating — [Sofascore search](https://www.sofascore.com/api/v1/search/all?q=Serie%20A), [Seasons](https://www.sofascore.com/api/v1/unique-tournament/23/seasons), [Event 16285093 statistics](https://www.sofascore.com/api/v1/event/16285093/statistics).
- Sportradar declares "official" statistics for Italy Serie A in the League Timeline feed; Season Schedule has a cache TTL of 300 seconds, Sport Event Summary of 1 second; the documentation admits `trial` and `production` access and at most 3 seasons per competition (2 past + current) — [League Timeline](https://developer.sportradar.com/soccer/reference/soccer-league-timeline.md), [Season Schedule](https://developer.sportradar.com/soccer/reference/soccer-season-schedule.md), [Sport Event Summary](https://developer.sportradar.com/soccer/reference/soccer-sport-event-summary.md).
- Sportradar's portal offers "Sign Up For Free Trials", but publishes no prices in the documentation consulted — [Getting Started](https://developer.sportradar.com/getting-started/docs/get-started).
- Stats Perform/Opta describes real-time feeds with detailed analysis and "Opta Vision" (continuous XY tracking of the 22 players, synchronised with event data); the FAQs indicate REST, websocket, push/pull and S3, JSON and XML, with API key; for prices and access it refers to the sales team — [Opta Data Feeds](https://www.statsperform.com/products/opta-data-feeds/), [API and data delivery FAQ](https://www.statsperform.com/faqs/stats-perform-faqs-apis-data-delivery/).
- API-Football v3's RapidAPI page is reachable as HTML but plan and documentation details are not extractable from the served content; the official api-football.com documentation is protected by bot verification (HTTP 403) — [RapidAPI API-Football v3](https://rapidapi.com/api-sports/api/api-football-v3), [API-Football documentation](https://www.api-football.com/documentation-v3).
- FotMob is unofficial documentation of unauthenticated public JSON endpoints for `matchDetails`, `leagues`, `teams`, but the README notes that the terms of use forbid automated retrieval and that a takedown request is unresolved — [README Public-FotMob-API](https://raw.githubusercontent.com/pseudo-r/Public-FotMob-API/main/README.md).

### Inferences
- For immediate and legal use, football-data.org is the simplest route: Serie A already in the Free plan, but complete statistics need the add-ons and latency remains "delayed" in the free plan.
- For rich event data (xG, duels, positions) Sportradar and Opta are better suited, but require commercial negotiation; Sofascore is the quick unofficial substitute for exploration, not for a production dependency without verifying the terms.
- Sportradar's three-season maximum and football-data.org's 10 seasons of ML Pack Light must be kept in mind if recalibrating on 2017-18: the old season is not guaranteed by Sportradar.

### Gaps
- Prices, limits and API-Football/API-Sports endpoints unverified: documentation and pricing blocked by Cloudflare (HTTP 403) — [api-sports.io](https://api-sports.io/documentation/football/v3), [api-football.com](https://www.api-football.com/pricing).
- For Stats Perform/Opta I found no prices, free plan, public endpoints or explicit statement of Serie A coverage in the accessible pages — [FAQ](https://www.statsperform.com/faqs/stats-perform-faqs-apis-data-delivery/).
- I found no documented public API from Lega Serie A: the official site offers web pages, not a commercial endpoint — [Lega Serie A](https://www.legaseriea.it/serie-a).
- FotMob's README gives no Serie A ID in its examples (it uses the Premier League = 47), so that source's Serie A coverage was not verified — [README](https://raw.githubusercontent.com/pseudo-r/Public-FotMob-API/main/README.md).

## Which documented endpoints cover fixtures per matchday/league/season and match statistics?

### Takeaway
football-data.org has official `matchday` and `season` filters and a Match schema with statistics; Sofascore has empirical JSON endpoints for rounds and statistics; Sportradar offers `season schedule` and `sport event summary`, but no documented "round" filter in the feed consulted.

### Cited Findings
- football-data.org: the documentation shows `GET https://api.football-data.org/v4/competitions/DED/matches?matchday=23` and the Filters page defines `matchday` (integer) and `season` (4 digits, default current year); the Serie A code is `SA`, used in the examples `/v4/competitions/SA/scorers` — [Competition](https://docs.football-data.org/general/v4/competition.html), [Filters](https://docs.football-data.org/general/v4/filters.html).
- The Match resource is `GET https://api.football-data.org/v4/matches/{id}`; the documented example contains `matchday`, `lastUpdated`, `status` and a `statistics` object with corners, free kicks, goal kicks, offsides, fouls, possession, saves, throw-ins, shots, shots on target, cards — [Match](https://docs.football-data.org/general/v4/match.html).
- The documentation does not list a `/statistics` sub-endpoint: statistics are fields of the Match resource — [Match](https://docs.football-data.org/general/v4/match.html).
- Sofascore, verified 27/11/2026: `GET /api/v1/unique-tournament/23/season/95836/events/round/12` returns the matchday's 10 matches with `hasNextPage`; `GET /api/v1/event/16285093/statistics` returns periods `ALL`, `1ST`, `2ND` and groups Match overview, Shots, Attack, Passes, Duels, Defending, Goalkeeping — [Matchday 12](https://www.sofascore.com/api/v1/unique-tournament/23/season/95836/events/round/12), [Statistics](https://www.sofascore.com/api/v1/event/16285093/statistics).
- Sportradar: `GET https://api.sportradar.com/soccer/{access_level}/v4/{language_code}/seasons/{season_id}/schedules.{format}` (access_level `trial` or `production`, format `json`/`xml`, `start`/`offset` parameters) and `GET https://api.sportradar.com/soccer/{access_level}/v4/{language_code}/sport_events/{sport_event_id}/summary.{format}` — [Season Schedule](https://developer.sportradar.com/soccer/reference/soccer-season-schedule.md), [Sport Event Summary](https://developer.sportradar.com/soccer/reference/soccer-sport-event-summary.md).
- Also Sportradar: `league_timeline.{format}` provides statistics aligned with leagues' official sites, including Italy Serie A, with TTL 300 seconds — [League Timeline](https://developer.sportradar.com/soccer/reference/soccer-league-timeline.md).

### Inferences
- Calcio Vero's minimal schema could be: `/v4/competitions/SA/matches?season=2026&matchday=12` for matches, then `/v4/matches/{id}` for detail and statistics, paying the add-ons if xG/passes/duels are needed.
- Sofascore allows the same flow without a token (`events/round/{n}` → `event/{id}/statistics`), but it is an undocumented and unofficial API.
- Sportradar covers league+season and single event; I found no round parameter in the Season Schedule documentation: the matchday filter must be reconstructed from the payload.

### Gaps
- I did not verify with an authenticated call that `/v4/competitions/SA/matches?season=2026&matchday=12` responds with the expected data: I verified the endpoint's shape from the documentation, not the live response — [Competition](https://docs.football-data.org/general/v4/competition.html).
- API-Football endpoints and parameters for `fixtures?league=...&season=...&round=...` are not confirmed by an accessible source — [Documentation](https://www.api-football.com/documentation-v3).

## Which sources do not cover Serie A or do not appear up-to-date, and what remains to verify?

### Takeaway
The source "Sofascore uniqueTournament 8" is NOT Serie A but LaLiga; premium official sources do not offer complete public verification; Lega Serie A exposes no documented public API.

### Cited Findings
- `GET https://www.sofascore.com/api/v1/unique-tournament/8/seasons` returns "LaLiga 26/27" (id 97268) and Spanish Liga seasons, not Serie A — [Sofascore tournament 8](https://www.sofascore.com/api/v1/unique-tournament/8/seasons).
- The correct Serie A ID is 23, with 2026/27 season id 95836 — [Search](https://www.sofascore.com/api/v1/search/all?q=Serie%20A), [Seasons](https://www.sofascore.com/api/v1/unique-tournament/23/seasons).
- The Lega's `/it/serie-a/calendario-risultati` URL returns a 307 redirect to the site with no useful content in the direct fetch; via text reading you reach the `/serie-a` page with navigation only — [Lega Serie A](https://www.legaseriea.it/it/serie-a/calendario-risultati).
- API-Football and api-sports.io documentation is unreadable without passing bot verification (HTTP 403), so there are no plan numbers or coverage to cite — [api-football.com](https://www.api-football.com/documentation-v3), [api-sports.io](https://api-sports.io/documentation/football/v3).

### Inferences
- Any pipeline using Sofascore ID 8 for Serie A would be structurally wrong: the correct ID is 23.
- Claims about API-Football, Opta and Lega Serie A must be treated as incomplete until documentation or a contract is available.

### Gaps
- Not verified whether an API-Football free plan sufficient for 380 matches and statistics exists, nor the cost of the useful plan — [RapidAPI](https://rapidapi.com/api-sports/api/api-football-v3).
- Not verified 2017-18 season coverage in current sources: Sportradar declares at most 3 seasons per competition, football-data.org sells 10 seasons only in ML Pack Light — [Season Schedule](https://developer.sportradar.com/soccer/reference/soccer-season-schedule.md), [Pricing](https://www.football-data.org/pricing).
- Not measured the numerical latency of football-data.org, Sofascore, Stats Perform or Lega: only Sportradar publishes explicit TTLs — [Pricing](https://www.football-data.org/pricing), [Sport Event Summary](https://developer.sportradar.com/soccer/reference/soccer-sport-event-summary.md).
