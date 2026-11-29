# Crediti delle fonti reali

Indice delle fonti statistiche reali importate nel riferimento L0. Ogni provider
sta in **un solo file**: per rimuoverlo basta cancellare quel file e la sua riga
in questo indice. I numeri sono misure, non parametri; nessun numero e' stato
scelto guardando il motore (A5-bis). Le fonti aggregate non sono verita' sulle
scelte dei giocatori (ADR-116, partita vera + LUNA).

| File | Credit obbligatorio | URL | Licenza — testo esatto | Ruolo | Dataset |
|---|---|---|---|---|---|
| `sources/openplay.json` | **openplay (Noah Bair)** | https://github.com/nlbair/openplay/releases/tag/data-v0.1.0 | `CC BY 4.0 (dichiarata dal maintainer 29/11/2026); LICENSE letterale del repo: 'You may share and adapt the data for any purpose as long as you give credit' -- testo integrale in CREDITS.md; il file LICENSE non nomina esplicitamente CC BY 4.0` (vedi testo letterale sotto) | `truth`, `event`, `actor_attributable: true` | 60 (5 leghe × 12 stagioni, 2014-15…2025-26) |
| `sources/openplay_players.json` | **openplay (Noah Bair)** | https://github.com/nlbair/openplay/releases/tag/data-v0.1.0 | `CC BY 4.0 (dichiarata dal maintainer 29/11/2026); LICENSE letterale del repo: 'You may share and adapt the data for any purpose as long as you give credit' -- testo integrale in CREDITS.md; il file LICENSE non nomina esplicitamente CC BY 4.0` (vedi testo letterale sotto) | `estimate`, `player`, `actor_attributable: true` | 10 (5 leghe × 2 stagioni: 2017-18, 2025-26; 50 posizioni, 7 `characteristics` derivate) |
| `sources/football-data.json` | **Football-Data.co.uk** | https://www.football-data.co.uk/mmz4281/ | `NOT intended for commerical or AI data training projects (https://www.football-data.co.uk/contact.php); il maintainer ne accetta la contestazione (29/11/2026)` — clausola letterale sotto | `cross-check`, `aggregate`, `actor_attributable: false` | 20 (10 top flight + 10 serie inferiori; 5 leghe × 2 stagioni: 2017-18, 2025-26) |
| `sources/skillcorner_opendata.json` | **SkillCorner** (joint initiative SkillCorner + PySport) | https://github.com/SkillCorner/opendata | `MIT License, Copyright (c) 2020 SkillCorner. https://skillcorner.com` — testo integrale sotto. Nessun LICENSE separato per i CSV; README: `if you use the data, we kindly ask that you credit SkillCorner` — **zona grigia**, dichiarata sotto | `research`, `phase`, `actor_attributable: true` — **mai truth** | 2 (phases_of_play: 20 partite/8834 fasi; dynamic_events: 20 partite/94361 eventi) |
| `sources/openplay_formations.json` | **openplay (Noah Bair)** | https://github.com/nlbair/openplay/releases/tag/data-v0.1.0 | `CC BY 4.0 (dichiarata dal maintainer 29/11/2026); LICENSE letterale del repo: 'You may share and adapt the data for any purpose as long as you give credit' -- testo integrale in CREDITS.md; il file LICENSE non nomina esplicitamente CC BY 4.0` (vedi testo letterale sopra) | `research`, `spell`, `actor_attributable: true` — **mai truth** | 1 (245.468 spell, 26.547 partite, 23 formazioni, 125 coppie competizione/stagione su 16 comp) |
| `sources/metrica_symmetrica.json` | **© Metrica Sports** (dati) + **Yang Peduto** (codice symmetrica) | https://github.com/metrica-sports/sample-data ; https://github.com/yangpeduto/symmetrica | `DATI: LICENZA NON DICHIARATA (nessun file LICENSE nel repo); README letterale: 'Please be responsible with the use of this data.' / 'If you use it for anything public, please aknowledge the source.'` — `CODICE: MIT License, Copyright (c) 2026 Yang Peduto` — testo integrale sotto | `research`, `team-side aggregate`, `actor_attributable: false` — **mai truth** | 2 (2 partite anonimizzate + misura locale preesistente in `block.json:16`) |

Le righe nuove sono fonti **tattiche**, non statistiche di partita: nessuna di esse e' verita' e nessuna impone valori alle rose (ADR-116, DD-121). Per rimuovere ciascuna fonte: eliminare il file e la sua riga in questo indice (dettaglio in §Rimozione). Le dimensioni sono: `skillcorner_opendata.json` 14428 byte, `openplay_formations.json` 18836 byte, `metrica_symmetrica.json` 5249 byte — tutte sotto i 200 KB richiesti per i file nuovi.

`sha256` di `openplay.json`: `7529b1c4890819ed868978cd54d40f66aca913481850211e96e074b432919803`
— SHA-256 del file grezzo `team_match_stats.parquet` del release `data-v0.1.0`,
non del JSON. `sha256` di `football-data.json` e' l'hash di un manifesto canonico
`URL SHA256` (20 righe, una per CSV, 10 top flight + 10 serie inferiori), elencato
nel campo `provenance_note`. `openplay_players.json` non ha un campo `sha256`
nello schema: gli hash dei due grezzi sono nel campo `provenance_note`:

- `player_match_stats.parquet`: `0acfaeb979ac67faede18d388181c20a5e65a4c2b79c646f5e87d96c9279366d`
- `lineups.parquet`: `696dbf1cae092803894c5f2298c60bca6fb9eaaa6cb1c0e843b115121c39db76`

## Provenienza openplay — testo letterale del LICENSE

Dal file https://github.com/nlbair/openplay/blob/main/LICENSE (copiato
letteralmente, spazio finale compreso dopo `pages.`):

```text
You may share and adapt the data for any purpose as long as you give credit:

    openplay (Noah Bair), https://github.com/nlbair/openplay

The underlying match event data was collected from public match pages. 

Rights holders who want material removed can email noahlbair@gmail.com.
```

Nota di trasparenza: il LICENSE **non** contiene la stringa `CC BY 4.0`; la
designazione CC BY 4.0 e' dichiarata dal maintainer il 29/11/2026 e va trattata
come tale. Il testo qui sopra e' la licenza effettiva pubblicata e non va
nascondere che i dati grezzi provengono da pagine match pubbliche e che i
titolari possono chiedere la rimozione scrivendo a `noahlbair@gmail.com`.
Le statistiche derivano da eventi attribuibili a giocatori (la release ha
anche `player_match_stats.parquet` con gli stessi conteggi per giocatore); i
JSON riportano pero' totali per partita, quindi il ruolo di verita' va verificato
nel manifesto dal maintainer prima di collegarli come `truth`.

## Stime per giocatore — openplay_players.json

Servono a guidare la compilazione delle rose, non a tarare il motore. Metodo:
per ogni giocatore si sommano minuti e conteggi delle 17 metriche nell'arco
della lega/stagione; si scartano i giocatori con meno di 900 minuti totali
(circa 10 partite); il valore per 90 e' `sum * 90 / minutes_played`. Media e DS
campionari (`ddof=1`, 3 decimali) sono calcolate tra i giocatori qualificati di
ogni ruolo. `matches` conta le partite distinte con almeno un qualificato del
ruolo, `players` conta i qualificati. I giocatori con sola posizione `Sub` e
nessuna posizione di partenza sono esclusi.

Mappa dei 16 codici sorgente nei 5 ruoli (riportata anche nel campo `definition`
di ogni posizione e in `provenance_note`):

| Ruolo | Codici `lineups.position` |
|---|---|
| `goalkeeper` | GK |
| `defender` | DC, DL, DR |
| `midfielder` | DMC, DML, DMR, MC, AMC |
| `winger` | ML, MR, AML, AMR, FWL, FWR |
| `forward` | FW |

**Cosa e' stato omesso e perche'**: generando tutte e 12 le stagioni il file
era di 1.134.046 byte, oltre il limite di 500 KB; sono state quindi tenute
solo **2017-18 e 2025-26** (10 dataset, 50 posizioni, 192.566 byte). Le 10
stagioni 2014-15, 2015-16, 2016-17, 2018-19, 2019-20, 2020-21, 2021-22,
2022-23, 2023-24, 2024-25 **non sono incluse**. Nessun ruolo e' stato omesso
per scarsa numerosita': tutti i 50 ruoli hanno almeno 20 giocatori qualificati.
Nessun numero e' stato scelto guardando il motore (A5-bis): sono medie reali
dichiarate. Sono stime di produzione media, non verita' sulle scelte; vale il
filtro LUNA (ADR-116, partita vera + LUNA: l'agency e' nel COME esegue, non nel
QUALE gesto; la tattica da' solo tendenze).

**`characteristics`**: le 7 caratteristiche derivate (`maximal_force`,
`game_reading`, `decision_making`, `risk_management`, `finishing`, `left_foot`,
`right_foot`) sono **stime derivate da fonti reali per guidare le rose, NON
valori di taratura del simulatore**: vanno trattate come dati osservati in L2,
non come verita' L0. I nomi sono esatti (`ds-calculator/src/lib.rs:54-81`,
`name()` :88-97); gli attributi sono del **giocatore**, non del gesto e non del
gestore (FM/LUNA). Ogni valore e' 0..1 con media/DS campionari (`ddof=1`) e la
formula di derivazione e' scritta in `definition`.

Formule (tutte da colonne reali, nessun numero del motore):

- `finishing` = `0.6*(goals/shots)+0.4*((shots_on_target-goals)/shots)`;
  `shots_on_target` include i gol, quindi si usa la parte non-gol per non
  contarli due volte.
- `game_reading` = `0.4*(passes_completed/passes)+0.3*(progressive_passes/passes_completed)+0.3*min(key_passes_per90/1.959,1)`.
- `decision_making` = `(passes_completed+shots_on_target+dribbles_completed)/(passes+shots+dribbles)`:
  denominatore = azioni tentate reali.
- `risk_management` = `0.35*(1-min(fouls_committed_per90/2.041,1))+0.35*(dribbles_completed/dribbles)+0.30*(forward/(forward+backward))`,
  con direzione da `events::x/end_x` (`end_x > x` = avanti).
- `maximal_force` = `0.7*(aerials_won/aerials)+0.3*min(headed_shots_per90/0.676,1)`:
  **proxy comportamentale** dei duelli aerei, non misura di forza.
- `left_foot`/`right_foot` = quota di tiri con `q_LeftFoot`/`q_RightFoot` su
  tutti i tiri col piede (`shots.parquet::body_part`, qualificatori openplay);
  head/other esclusi, complementari (somma 1).

Anchor `1.959` (key pass/90), `2.041` (falli/90), `0.676` (tiri di testa/90)
sono p95 **osservati** sui 3344 giocatori qualificati reali, dichiarati per
iscrizione e non tarati sul motore o su bande L0 (A5-bis).

**Caratteristiche omesse e perche'**: `explosive_force`, `acceleration`,
`max_speed` — openplay non ha velocita' o dati di forza/esplosivita'; non sono
state derivate da contatti. `left_foot`/`right_foot` sono omessi per i
**goalkeeper** in tutti i 10 dataset: hanno meno di 20 giocatori con tiri col
piede (di solito 0-3), quindi nessuna stima e' stata inventata. Le altre 40
posizioni hanno tutte e 7 le caratteristiche; i 10 goalkeeper ne hanno 5.

## Serie inferiori — football-data.json

Aggiunti 10 dataset con codici **I2=Serie B, E1=Championship, SP2=Segunda
Division, D2=2. Bundesliga, F2=Ligue 2**, stagioni 2017-18 e 2025-26. Stesso
formato dei 10 dataset esistenti: `role: cross-check`, `granularity: aggregate`,
`actor_attributable: false`, clausola letterale invariata. La `sha256` copre ora
le 20 CSV.

- **F2 2017-18 (Ligue 2)**: la CSV non contiene le colonne `HF` e `AF` (ha
  `HFKC`/`AFKC`, che sono calci franco conceduti, non falli commessi). La
  metrica `fouls` **non e' stata calcolata** e non e' stata inventata: il
  dataset ha 6 metriche invece di 7.
- **F2 2025-26**: 1 riga con statistiche mancanti e' stata scartata (306 -> 305
  partite); nessun valore e' stato inventato.
- Le altre 9 CSV hanno tutte le 14 colonne richieste e nessuna riga mancante.

## Clausola football-data.co.uk — testo letterale

Dalla pagina https://www.football-data.co.uk/contact.php, sezione *Fair data
usage policy*:

> It is NOT intended for commerical or AI data training projects which may involve the use of automated bots/scrapers placing heavy data demands on the host server.

Il maintainer ne accetta la contestazione (29/11/2026): la fonte entra come
**cross-check aggregate**, non come verita' e non come addestramento. Le CSV sono
stati aggregati di squadra: non dicono come un giocatore abbia letto la scena e
scelto COME agire.

## Fonti tattiche — licenze letterali e zona grigia

### SkillCorner Open Data

`LICENSE` del repo (https://github.com/SkillCorner/opendata/blob/master/LICENSE), testo integrale:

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

L'MIT copre il **Software** (codice e documentazione del repo), non una licenza
dati separata. Il README (branch `master`) dice letteralmente:

> Thus, if you use the data, we kindly ask that you credit SkillCorner and hope you'll notify us on Twitter so we can follow the great work being done with this data.

e nella sezione *Motivation*:

> Provide access to tracking data to researchers and the sports analytics community.

**Contraddizione dichiarata (con evidenza)**: la consegna descriveva la licenza
come «open per ricerca con credito, uso commerciale richiede accordo separato».
Nel repo **non** compare la clausola `research-only` ne' un divieto commerciale
esplicito per i CSV; l'unica licenza file e' l'MIT sopra. La frase
«commercial use requires a separate SkillCorner licence» e' stata trovata in una
pagina di terzi (Hugging Face `peggy44/PremierLeague25-26`), non nella fonte
SkillCorner. La zona grigia resta quindi: credito obbligatorio richiesto,
copertura commerciale dei dati **non verificabile** dalla licenza pubblicata.
Seconda contraddizione dichiarata: il README dice «10 matches», ma
`data/matches/` contiene **20** directory e `data/matches.json` **20** voci
(competition_id 61, season_id 95, 2024-11-23 … 2025-05-17). Sono state
importate tutte le 20 con le etichette high/medium/low_block del provider.

### Metrica Sports + symmetrica

Il repo dei dati https://github.com/metrica-sports/sample-data contiene solo
`README.md`, `data/`, `documentation/` — **nessun file LICENSE**. Testo
letterale della sezione *Legal stuff*:

> - Please be responsible with the use of this data.
> - If you use it for anything public, please aknowledge the source.

(`aknowledge` e' la grafia del testo originale). I dati non hanno quindi una
licenza chiaramente dichiarata: **non sono verita'**, non sono stati scaricati
nel bundle e non vanno redistribuiti come grezzi. Il codice di
https://github.com/yangpeduto/symmetrica e' MIT, testo integrale:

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

README symmetrica, *Credits*: «Tracking and event data: © Metrica Sports,
published as open sample data. Built by Yang Peduto». Lo stesso README dichiara
«The raw data is downloaded from Metrica's repository into `data/` and is not
redistributed here». I valori riportati nel JSON sono quelli **pubblicati**
nella tabella *Results on the Metrica sample games* (2 partite, 4 squadre), non
una ricalcolazione e non una taratura.

### openplay — tre file

Lo schieramento e' lo stesso provider di `openplay.json` e
`openplay_players.json`, ma sta in un file proprio. **Per rimuovere openplay
occorre cancellare tre file**: `sources/openplay.json`,
`sources/openplay_players.json`, `sources/openplay_formations.json`, e le
rispettive tre righe di questo indice. Il grezzo e'
`formations.parquet` (6.255.372 byte, sha256
`279615d3899eca34e4fe359f7fbdc66b890bd5227c857ef7daea0611e57ecf4e`), non
presente nel bundle.

## Regole di derivazione (A5-bis) e mappatura su BlockHeight/Width

- **SkillCorner — regola dichiarata**: le etichette `high_block`,
  `medium_block`, `low_block` sono quelle del provider (`phases_of_play`), non
  soglie scelte da noi. Media e DS sono calcolati sulle righe con valore non
  nullo (`ddof=1`, 3 decimali), campione 20 partite/8834 fasi; il conteggio `n`
  e' riportato per ogni media. Per la pressione: `high = overall_pressure_start
  in {high_pressure, very_high_pressure}`, `low = in {low_pressure,
  no_pressure}`, solo sulle 16.604 righe etichettate di `dynamic_events`
  (4089 high = 0,2463; 8125 low = 0,4893). Nessun numero e' stato scelto
  guardando una metrica del motore (A5-bis).
- **openplay formations**: `formation_slots` e' una lista ordinata di slot,
  **non** una coordinata. Dà lo schieramento (chi gioca in che modulo), non
  blocco, ampiezza, profondita' o altezza della linea.
- **Metrica/symmetrica**: block width/depth e line height sono misure
  **d'insieme** (distanza tra i giocatori piu' larghi, conv hull, centro del
  blocco); PPDA e counter-press regains sono definizioni di analisi con soglie
  dichiarate dal provider della metrica (5 s, 40 m, 60% del campo), non
  comandi al giocatore.
- **Cosa si puo' mappare**: solo come **ordine di grandezza e cross-check** su
  `L0-match/balance/block.json` (47,3 m con palla, 37,0 m senza, shift 0,27)
  e sulla distinzione alta/bassa pressione come **tendenza descrittiva**. Le
  etichette del provider non sostituiscono l'intenzione del coach ne' la
  lettura della scena del giocatore (DD-41, ADR-062, LUNA).
- **Cosa NON si puo' mappare**: nessuna di queste fonti produce un valore
  `BlockHeight`/`BlockWidth` del simulatore. Non esiste una formula dichiarata
  che converta `high_block`/`low_block`, uno slot di formazione o un PPDA in
  centimetri di blocco: convertirli significherebbe inventare un numero, non
  importare una misura. I 20 match A-League e le 2 partite Metrica non coprono
  la Serie A e non sono una verita' L0 (DD-121).

## Fonti tattiche escluse o da verificare

- **TacSIm — DA VERIFICARE, nessun file sorgente importato**. Articolo: Wen,
  Wang, Wang, *TacSIm: A Dataset and Benchmark for Football Tactical Style
  Imitation*, CVPR 2026 pp. 20014-20023,
  https://openaccess.thecvf.com/content/CVPR2026/html/Wen_TacSIm_A_Dataset_and_Benchmark_for_Football_Tactical_Style_Imitation_CVPR_2026_paper.html
  e https://arxiv.org/abs/2603.25199. L'HTML arXiv riporta «License: CC BY 4.0»
  per **l'articolo**, non per i dati. Il link «available at TacSIm» della CVF
  non e' un URL. Il dataset indicato, https://huggingface.co/datasets/pengsc/TacSIm,
  ha una card **senza campo `license`**, con esempi di codice contenenti
  l'placeholder `YOUR_USERNAME/TacSIm`, e l'API
  https://huggingface.co/api/datasets/pengsc/TacSIm/tree/main?recursive=true
  elenca solo `.gitattributes` e `README.md`: **nessun CSV scaricabile**. La
  licenza esatta dei dati e la disponibilità effettiva non sono verificabili;
  non e' stato inventato alcun file ne' alcun valore.
- **StatsBomb 360 — ESCLUSA**: nessun dato StatsBomb, nessun file sorgente.
  `research_notes/Fonti statistiche Serie A aggiornate/licenze_e_costi.md:11`
  dice: «StatsBomb Open Data è gratuito ma **research-only**: il contratto
  vieta esplicitamente lo sfruttamento commerciale dei dati *e di qualsiasi
  analisi derivata*. È quindi incompatibile con un videogioco commerciale senza
  accordo separato»; la linea 35 aggiunge: «il divieto 1.2.2 colpisce anche le
  **analisi derivate**, quindi l'uso in un simulatore commerciale richiede
  accordo, non assunto come "open data gratuito"». Clausola letterale
  dell'User Agreement (8 settembre 2023), sempre in quel file: «1.2.2.
  commercially exploit the data or any analysis derived from the use of the
  Service;». Per questo e' citata solo come esclusa, non importata.

## Cosa non e' stato importato

- `serie-a-2017-18.json` (Wyscout 2017-18, CC BY 4.0) **resta dov'era** e non e'
  stato duplicato: e' il riferimento storico gia' presente.
- StatsBomb (research-only) e Sofascore (ToS restrittive) **non** sono importati
  per licenza.
- openplay: omesse `stoppage_first_half_min` e `stoppage_second_half_min`, le cui
  colonne non esistono in `team_match_stats.parquet`. Tutte le altre colonne
  richieste sono presenti in tutte le 60 leghe/stagioni.
- openplay_players: omesse 10 stagioni su 12 per il limite dei 500 KB (vedi
  sopra); omessi i giocatori sotto 900 minuti e quelli senza posizione di
  partenza.
- football-data: importate solo 2017-18 e 2025-26; le altre stagioni non sono
  state scaricate. Tutte le 14 colonne necessarie sono presenti nelle CSV, tranne
  `HF`/`AF` in F2 2017-18 (dichiarato sopra).
- **Serie C**: non importabile da football-data.co.uk. Serve football-data.org
  **ML Pack Light (€29/mese)** e una chiave API; senza chiave non ci sono dati.
  Nessuna CSV Serie C e' stata inventata.
- `openfootball/football.json` copre Serie A/B ma **solo risultati** (nessuna
  statistica di giocatore o di squadra): non e' una fonte per queste stime.
- Dimensioni: `openplay.json` 198408 byte, `football-data.json` 24852 byte,
  `openplay_players.json` 294709 byte (dopo l'aggiunta di `characteristics`).
  Ogni file e' sotto i 500 KB. Ogni dataset ha `matches > 100`, medie e DS finiti
  e non negativi.
- **SkillCorner**: i 40 CSV grezzi (20 `phases_of_play` + 20 `dynamic_events`)
  sono stati scaricati solo in temp e **non** sono nel repo; nel JSON sono
  riportate aggregazioni e gli hash dei grezzi. Il README parla di 10 partite,
  i dati presenti sono 20: dichiarato sopra, non risolto.
- **Metrica**: i CSV di tracking/eventi **non** sono stati scaricati ne' messi
  nel bundle: la licenza dei dati non e' dichiarata e symmetrica stessa non li
  redistribuisce. Solo i valori aggregati pubblicati sono citati come research.
- **openplay_formations**: il parquet grezzo (6,2 MB) non e' nel repo; dal file
  sono stati importati conteggi e definizioni, **non** le liste `player_ids` e
  `formation_slots` riga per riga (servirebbe un file molto piu' grande e non
  darebbe coordinate). Nessuna formazione e' stata tradotta in blocco.
- **TacSIm**: nessun file, nessun dato, nessun numero: repository Hugging Face
  senza CSV e senza licenza dichiarata (dettaglio nella sezione dedicata).
- **StatsBomb 360**: escluso per licenza research-only e divieto sulle analisi
  derivate (dettaglio nella sezione dedicata).

## Decisioni di mappatura (da leggere prima di confrontare)

- Ogni valore di `openplay.json` e `football-data.json` e' **per partita, due
  squadre insieme**; le due righe di squadra vengono sommate, poi si calcolano
  media e DS campionari (`ddof=1`) arrotondati a 3 decimali. I calci della serie
  dei rigori sono esclusi.
- `goals`: si somma solo `goals_for` sulle due righe. La somma richiesta di
  `goals_for + goals_against` su entrambe le righe conta ogni gol due volte
  (5.353 contro 2.676 nel 2017-18); 2.676 e' anche il valore Wyscout e
  football-data. La correzione e' nel campo `definition`.
- `ground_duels` e' un **proxy non equivalente**: colonna `tackles` (tentativi di
  tackle), non duelli a terra generici.
- `yellow_cards` = `yellow_cards + second_yellows` e `red_cards` = `red_cards +
  second_yellows`: le due metriche **si sovrappongono** sul secondo giallo e non
  vanno sommate. `red_cards` da solo conteggia solo i rossi diretti.
- `aerial_duels` = `aerials`, conteggiato per giocatore: sommando le due squadre
  si contano entrambi i partecipanti alla contesa, mentre Wyscout dimezza il
  conteggio per giocatore. Non confrontabile senza questa precisazione.
- `crosses` include le rimesse laterali e i calci piazzati, Wyscout conta solo i
  cross in gioco aperto; `interceptions` e' un tag evento, Wyscout conta ogni
  passaggio letto e intercettato.
- Le stime per giocatore sono **per 90 minuti**, quindi non confrontabili
  direttamente con i totali per partita di `openplay.json`: un centrocampista fa
  ~47 passaggi/90 (Serie A 2017-18) contro i ~1011 passaggi/partita di
  `openplay.json` (due squadre insieme, ~506 a squadra).

## Caratteristiche derivate per le rose

Il blocco `characteristics` di `sources/openplay_players.json` contiene stime
normalizzate 0..1 di `finishing`, `game_reading`, `decision_making` e
`risk_management`, con la formula di derivazione scritta in
`characteristics_method.derivations`. Sono **dati osservati reali** per guidare
la compilazione delle rose in L2: gli attributi sono del giocatore e non del
gesto o del gestore (LUNA/FM). Non sono tarature del simulatore e non entrano
nel confronto L0 (A5-bis). `explosive_force`, `maximal_force`, `acceleration`,
`max_speed`, `left_foot` e `right_foot` sono **omessi e dichiarati**, perché
openplay non pubblica velocità, forza o qualificatori sul piede: non si
inventa una caratteristica senza fonte.

Il file è passato da 192.566 a 243.517 byte con l'aggiunta; resta sotto il
limite di 500 KB dichiarato. Le 10 stagioni 2014-16, 2018-25 omesse per
dimensione restano elencate sopra.

## Rimozione

- Per rimuovere la fonte: eliminare `sources/openplay.json` e la sua riga in questo indice.
- Per rimuovere la fonte: eliminare `sources/openplay_players.json` e la sua riga in questo indice.
- Per rimuovere la fonte: eliminare `sources/openplay_formations.json` e la sua riga in questo indice.
- **openplay**: per rimuovere completamente il provider vanno eliminati **tre**
  file (`openplay.json`, `openplay_players.json`, `openplay_formations.json`) e
  le loro tre righe in questo indice.
- Per rimuovere la fonte: eliminare `sources/football-data.json` e la sua riga in questo indice.
- Per rimuovere la fonte: eliminare `sources/skillcorner_opendata.json` e la sua riga in questo indice.
- Per rimuovere la fonte: eliminare `sources/metrica_symmetrica.json` e la sua riga in questo indice.
- TacSIm e StatsBomb 360 non hanno file da rimuovere: per tacitare le note,
  eliminare le rispettive voci nella sezione «Fonti tattiche escluse o da verificare».
