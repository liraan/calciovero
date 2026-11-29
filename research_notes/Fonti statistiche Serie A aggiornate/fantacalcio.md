# Fantacalcio as a source of up-to-date Serie A statistics (as of 27 November 2026)

Verification performed on 27/11/2026. Labels: **[VERIFIED]** = read directly on the cited page; **[INFERENCE]** = my inference, not the source's claim. The internal web-search tool answered `HTTP 402` to all queries, so pages were verified with direct fetch/curl. Unreachable pages or those with 404/soft-404 responses are flagged. No repo code file was modified.

## 1. What statistics does Fantacalcio publish, at what level and with what definitions?

### Takeaway
**[VERIFIED]** The page called "Statistiche" is a **cumulative fantasy ranking per footballer**, not a report of match acts: PV, MV, Fantamedia, goals, goals conceded, penalties, penalties saved, assists, cautions and send-offs. **[VERIFIED]** It exposes no shots, passes, shots on target, corners, offsides, fouls, saves, duels, possession, clearances, throw-ins or coordinates. **[VERIFIED]** The only definitions visible on the page are the columns' `title`s; there is no linked glossary. Assists instead have a Fantacalcio editorial rule, not Wyscout's definition.

### Cited Findings
- **[VERIFIED]** The page title is "Statistiche Fantacalcio Serie A - Stagione 2026/27"; the table has columns `Calciatore`, `Sq`, `PV` (title: "Partite a voto"), `MV` ("Media voto"), `FM` ("Fantamedia"), `Gol`, `GS` ("Gol subiti"), `Rig` ("Rigori segnati / tirati"), `RP` ("Rigori parati"), `Ass`, `Amm`, `Esp`. The "Scegli visualizzazione" modal offers **only these columns**, with 1 minimum and 8 maximum visible — [Source](https://www.fantacalcio.it/statistiche-serie-a)
- **[VERIFIED]** The `/riepilogo`, `/gol`, `/assist`, `/rigori`, `/medie` views have **the same columns**; only sorting/subset changes, not the data vocabulary — [Source](https://www.fantacalcio.it/statistiche-serie-a/2026-27/fantacalcio/riepilogo); [Source](https://www.fantacalcio.it/statistiche-serie-a/2026-27/fantacalcio/gol); [Source](https://www.fantacalcio.it/statistiche-serie-a/2026-27/fantacalcio/assist); [Source](https://www.fantacalcio.it/statistiche-serie-a/2026-27/fantacalcio/rigori); [Source](https://www.fantacalcio.it/statistiche-serie-a/2026-27/fantacalcio/medie)
- **[VERIFIED]** Filters are: search, season (2015/16–2026/27), editorial team, appearances, role (classic/mantra) and team. **There is no matchday filter** — [Source](https://www.fantacalcio.it/statistiche-serie-a)
- **[VERIFIED]** The `statistico` option is a **rating editorial team**, not an alternative statistical source: in the HTML the commented radio says "Voto Statistico". Comparing the same first row (Malen), switching from `fantacalcio` to `statistico` changes only `MV` 6.82 → 6.73 and `FM` 10.14 → 10.05; goals 12, pens 0/0, assists 2, cautions 1, send-offs 1 stay identical — [Source](https://www.fantacalcio.it/statistiche-serie-a); [Source](https://www.fantacalcio.it/statistiche-serie-a/2026-27/statistico)
- **[VERIFIED]** The team page shows "Marcatori", "Assist", "Tiratori" (with "Dati non disponibili" under "Rigori") and "Disciplina" with "Cartellini gialli" and "Cartellini rossi": these are team aggregates, not shot/pass counts — [Source](https://www.fantacalcio.it/serie-a/squadre/atalanta)
- **[VERIFIED]** The Atalanta-Inter match page (matchday 12) has a timeline with labels "Calcio d'inizio", "Primo tempo", "Match terminato" and event types `Gol segnato`, `Gol subito`, `Rigore segnato`, `Ammonizione`, `Subentrato`. No shots, passes, saves, corners, duels or coordinates appear — [Source](https://www.fantacalcio.it/serie-a/calendario/12/2026-27/atalanta-inter/18065)
- **[VERIFIED]** Fantacalcio's official regulations define an assist as "un passaggio che contribuisce alla realizzazione di un gol", require "volontarietà", treat deflections with their own rules (2a–2e) and classify assists as `Soft`, `Standard`, `Gold` (Quality Assist) — [Source](https://www.fantacalcio.it/regolamenti/assist)

### Inferences
- **[INFERENCE]** The columns `Gol`, `Rig`, `Ass`, `Amm`, `Esp` are **counts of match facts**, but attributed by Fantacalcio rules; `MV` and `FM` are **fantasy-derived and weighted quantities**. `GS` and `RP` are counts derived from events, not event-level.
- **[INFERENCE]** "Statistico" does not solve the problem: it is an editorial team changing ratings, not a real-statistics feed. Using it as if it were Wyscout metrics would be a semantic error.
- **[INFERENCE]** With LUNA and real match: the counts say *which act was recorded*, not *how* the player read the scene; Fantacalcio gives no perception, positions, choice or latency. Assist rules are an editorial convention, not a measure of the act.
- **[INFERENCE]** For Calcio Vero the source covers at most 4–5 of the 22 metrics (goals, penalties, assists, cards, saves/penalties saved for goalkeepers only), and with its own definitions.

### Gaps
- Fantacalcio does not document the calculation of `MV`/`FM`, the threshold for "partita a voto", nor the counting rules of `Rig`, `RP`, `Amm`, `Esp` on the Statistics page; I found only the columns' `title`s.
- No "Fantacalcio → Wyscout 2017-18" mapping table is published; assists are documented, but with Fantacalcio's rules.
- Not verifiable whether goal counts include own goals or penalties differently from Wyscout: the page does not declare it.

## 2. Are they up to date with the last matchday? At what granularity?

### Takeaway
**[VERIFIED]** Yes, at fetch time the data are at **matchday 12**, the last completed: matchday 13 was scheduled for 27/11 at 20:45. **[VERIFIED]** However, the Statistics page is **cumulative for the season**, not per matchday and not per match; the match detail is only a summary event table.

### Cited Findings
- **[VERIFIED]** The 27/11/2026 homepage shows "Marcia di avvicinamento alle gare della 13a giornata" and the event "Serie A 2026-27 - 13° giornata - venezia-bologna" at `27/11 20:45` — [Source](https://www.fantacalcio.it/)
- **[VERIFIED]** "Cronache ultima giornata" points to matchday 12's calendar; the ratings page has title "Voti Fantacalcio Serie A 12 giornata - stagione 2026/27" — [Source](https://www.fantacalcio.it/serie-a/cronache-e-tabellini); [Source](https://www.fantacalcio.it/voti-fantacalcio-serie-a)
- **[VERIFIED]** In the Statistics table the maximum `PV` is 12 (69 players); there is no "last updated" date on the page — [Source](https://www.fantacalcio.it/statistiche-serie-a)
- **[VERIFIED]** The table is per **footballer** with his team; the team page gives some **team** aggregates; the match page gives a list of **events with minute**, not per-team statistics — [Source](https://www.fantacalcio.it/statistiche-serie-a); [Source](https://www.fantacalcio.it/serie-a/squadre/atalanta); [Source](https://www.fantacalcio.it/serie-a/calendario/12/2026-27/atalanta-inter/18065)

### Inferences
- **[INFERENCE]** Being "up to the last matchday" can only be verified by observing that `PV` reaches 12; it is not a contractual freshness guarantee, because the page declares no publication times or delays.
- **[INFERENCE]** For comparison with Wyscout you need a source with an event per match; Fantacalcio gives only the minute and the act's label in the match table, without positions, without a complete sequence and without a per-half split.

### Gaps
- Publication times, delays and data-correction policy are not declared on the pages verified.
- It is unclear whether and when the table is updated during an ongoing matchday: at fetch time matchday 13 had not started.

## 3. Technical extraction and legality for a distributed game

### Takeaway
**[VERIFIED]** The HTML is server-rendered and readable, but **there is no usable public API anonymously**: the Excel links in the pages answer `401`, and `/api`, `/api/v1`, `/rss` are soft-404s. **[VERIFIED]** The Terms of Use expressly forbid scraping and copying/reproduction/processing/dissemination of "Contents", which include "statistiche, tabelle", without written and express authorisation. **[INFERENCE]** A distributed game needs a written licence; I found no public price list or data contract.

### Cited Findings
- **[VERIFIED]** The Statistics page contains the link `/api/v1/Excel/stats/21/1`; the Ratings page contains `/api/v1/Excel/votes/21/12`. With an anonymous request, a session cookie and browser-like headers, both answer `401` with empty body — [Source](https://www.fantacalcio.it/statistiche-serie-a); [Source](https://www.fantacalcio.it/api/v1/Excel/stats/21/1); [Source](https://www.fantacalcio.it/api/v1/Excel/votes/21/12)
- **[VERIFIED]** `/api`, `/api/v1` and `/rss` redirect to `/404` — [Source](https://www.fantacalcio.it/api); [Source](https://www.fantacalcio.it/rss)
- **[VERIFIED]** `robots.txt` allows navigation except a few sections (`/ricerca`, `/probabiliformazioniseriea`, `/homesheet`, `/test/`); it declares no public data feed — [Source](https://www.fantacalcio.it/robots.txt)
- **[VERIFIED]** Terms of Use, "Versione Settembre 2026", **NAVIGAZIONE** (navigation) section: "Navigation within the Ecosystem is freely allowed to anyone." Immediately after, however: "In accessing and using the Ecosystem's Services – including viewing pages [...] and downloading content (such as in-depth articles, analysis and evaluation articles, editorials, **statistics, tables**, cartoons, – jointly, the 'Content') – the User must comply with the regulations in force as well as the rights of Fantacalcio and of third parties". And: "Fantacalcio reserves the right to pursue any unauthorised use of the Ecosystem and its Content" — [Source](https://www.fantacalcio.it/termini-e-condizioni)
- **[VERIFIED]** Still in the NAVIGAZIONE section: "use software programmes or other automatic or manual mechanisms to copy or access the Platform's pages or their Content (including systems for carrying out so-called scraping) without written and express authorisation from Fantacalcio or the third-party holder"; and "copy, reproduce, alter, modify, process, sell or otherwise disseminate the Content without express written authorisation from Fantacalcio or the third-party holder of the intellectual property rights [...]. It is understood that these prohibitions extend also to any processing of the data (whether lawful – i.e. previously expressly authorised by the Company – or unlawful)" — [Source](https://www.fantacalcio.it/termini-e-condizioni)
- **[VERIFIED]** The privacy notice is "Versione ottobre 2026" and concerns the user's personal data ("Informativa sul trattamento dei dati personali - Ecosistema Fantacalcio"), not a licence on sports data; the addresses published there are `privacy@fantacalcio.it` and `dpo@fantacalcio.it` — [Source](https://www.fantacalcio.it/privacy)
- **[VERIFIED]** The footer declares "© Fantacalcio S.R.L. P.IVA 10938501219 - Tutti i diritti riservati" ("All rights reserved") and "Fantacalcio è un marchio registrato da Fantacalcio S.r.l." ("Fantacalcio is a registered trademark of Fantacalcio S.r.l.") — [Source](https://www.fantacalcio.it/)
- **[VERIFIED]** `https://www.fantacalcio.com/` redirects permanently (`301`) to `https://www.fantacalcio.it/`; it is not a separate source — [Source](https://www.fantacalcio.com/)
- **[VERIFIED]** I found no separate "official Fantacalcio" of Lega Serie A/Gazzetta among the URLs verified: `fantacalcio.gazzetta.it` does not resolve, `gazzetta.it/Fantacalcio` answers 404, `legaseriea.it/it/fantacalcio` redirects to the Lega home — [Source](https://fantacalcio.gazzetta.it/); [Source](https://www.gazzetta.it/Fantacalcio/); [Source](https://www.legaseriea.it/it/fantacalcio)

### Inferences
- **[INFERENCE]** Even though the HTML is readable, a crawler extracting and keeping the tables falls under "meccanismi automatici [...] per copiare o accedere": written authorisation is needed. Transcribing the numbers into a distributed game falls under "elaborare [...] o comunque divulgare i Contenuti".
- **[INFERENCE]** The Excel link is not a public API: it is a protected endpoint, probably tied to an account; its presence in the HTML is not a usage licence.
- **[INFERENCE]** The economic cost cannot be determined from public pages: no price list, data-licensing contract or API documentation. It must be negotiated, or the source discarded.
- **[INFERENCE]** The privacy policy does not cover use of sports data in a third-party product: citing it as "permission" would be an error.

### Gaps
- Not verified whether a Fantacalcio account enables Excel export and under what conditions; anonymous test only.
- No licensing/commercial-data page or price found.
- Unclear who the "third rights holder" cited in the Terms is (Lega, statistics provider or others); the clause does not specify.
- No public API/JSON/RSS documentation found.

## 4. Comparability with Wyscout and practical alternatives

### Takeaway
**[VERIFIED]** Wyscout's definitions are specific and documented; Fantacalcio's are not, except assists which have their own editorial rule. **[INFERENCE]** Fantacalcio cannot replace Wyscout 2017-18 for Calcio Vero: nearly all granularity is missing and the semantics are not aligned. The most immediate free alternative for 2026-27 remains football-data.co.uk's aggregate CSV, with 7 metrics.

### Cited Findings
- **[VERIFIED]** Wyscout documents eventId/subEventId/tags and counting rules (e.g. `Pass` eventId 8/subEventId 85, `Successful` = tag 1801, exclusion of goal kicks/corners/throw-ins from passing statistics) — [Source](https://dataglossary.wyscout.com/pass/)
- **[VERIFIED]** Fantacalcio documents assists with deliberateness, deflections and quality (`Soft`/`Standard`/`Gold`), i.e. an editorial rule — [Source](https://www.fantacalcio.it/regolamenti/assist)
- **[VERIFIED]** football-data.co.uk publishes `mmz4281/2627/I1.csv` with `HS, AS, HST, AST, HF, AF, HC, AC, HY, AY, HR, AR` plus goals and xG; as of 27/11/2026 it has 120 rows, last match `23/11/2026 Monza-Fiorentina` — [Source](https://www.football-data.co.uk/mmz4281/2627/I1.csv); [Source](https://www.football-data.co.uk/data.php)
- **[VERIFIED]** StatsBomb open data distributes event-level JSON with attribution required, but does not contain men's Serie A 2026-27; men's Serie A present is 2015/16 and 1986/87 — [Source](https://github.com/hudl/open-data); [Source](https://raw.githubusercontent.com/statsbomb/open-data/master/data/competitions.json)
- **[VERIFIED]** openfootball/football.json has the 2026-27 folder with results only and CC0 1.0 licence — [Source](https://raw.githubusercontent.com/openfootball/football.json/master/2026-27/it.1.json); [Source](https://raw.githubusercontent.com/openfootball/football.json/master/LICENSE.md)

### Inferences
- **[INFERENCE]** Fantacalcio can be used at most as an **editorial cross-check** on goals/assists/cards, with an explicit DD: it cannot calibrate `ds-reference`'s 22 metrics and does not supply the missing acts (shots, passes, saves, duels, offsides, clearances, throw-ins, stoppage per half).
- **[INFERENCE]** The route preserving the current report's schema remains a licensed Wyscout API; football-data.co.uk's CSV is a partial comparison on 7 metrics, with definitions to verify one by one and no tuning by looking at the metric (A5-bis).
- **[INFERENCE]** Using Fantacalcio in a distributed game without written authorisation is a concrete legal risk, not just technical: the Terms forbid both automated acquisition and processing/dissemination.

### Gaps
- No official Fantacalcio ↔ Wyscout mapping for common metrics.
- No data-use licence for a distributed game found or negotiated.
- Not verifiable whether Fantacalcio's counts are correct on basic events: the source publishes neither definitions nor post-match verification methodology.
