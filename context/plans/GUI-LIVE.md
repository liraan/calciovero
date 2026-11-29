# Piano — la GUI come gioco live (ADR-059, passo 5)

- **Stato:** proposto il 2026-11-28; da approvare prima di applicare (RULES A1).
- **Decisione collegata:** DD-113 (proposta), emenda ADR-059 §5 e note di implementazione.
- **Fonti:** ADR-002 (FM è il metro, non il modello da copiare), ADR-055, ADR-059, ADR-060, ADR-061, ADR-068, `GAME.md` §2, `DECISIONS-2026-11-15.md` (niente codice morto), `GUI-DESIGN.md`.
- **Fuori da questo piano:** taratura L0, 3D, temi e grafica, build APK. Vengono dopo, con il loro piano e la loro anteprima. L'opzione bianco/nero ad alto contrasto va nelle impostazioni del menu di sistema (accessibilità), non fra i tre temi. Il guscio (barra, calendario, icone, schede magnetiche, tablet) è descritto in `GUI-DESIGN.md` §"Revisione della scrivania" e va mostrato con un'anteprima prima di essere applicato.

## L'obiettivo, in una frase

Le scelte del manager entrano nella partita della carriera **al tick in cui sono date**, cambiano quello che i giocatori leggono (non i loro numeri) e la partita si rigioca identica dal replay. FM è il metro per densità, gerarchia e velocità delle decisioni; la differenza nostra resta che un ordine è un'intenzione letta da attori che decidono come eseguirla (ADR-059 §3-4, ADR-068), non un modificatore.

## Cosa c'è già (non va riscritto)

- **Motore:** `Instruction { tick, order, channel }` e `Order::{Intention, Board, Quick, Transitions, Substitute}` (`L0-match/crates/ds-model/src/squad.rs:101-168`); consegna in `MatchState::tick` → `Bench::instruct_due` (`ds-match/src/state.rs:983-994`, `plugins/bench.rs:416-535`); cambi consumati alla sosta (`bench.rs:70-100`). ADR-059 passi 1-4 sono fatti (SIM 104, 138, 139, 142, 144, 146); golden con flusso fisso ai tick 18.000/36.000 (`tests/cases/golden_l0.rs:51-81`) e CLI `--instruct` (`tools/ds-demo/src/friendly.rs:34-37,199-213`).
- **Carriera:** `Career::proposal/places/give_lineup` (`ds-career/src/lib.rs:314-361`), `Career::watch` e `Watch::recorded()` (`:82-95,373-404`), `Season::input` con `InputGiven` datato (`ds-season/src/lib.rs:188-212`), `Matchday` che mette l'intenzione come istruzione a tick 0 (`ds-matchday/src/lib.rs:108-112`).
- **Vista:** `MatchView` legge il record, disegna, interpola e porta il playhead (`ds-gui-view/src/view.rs:74-119,257-262`); la narrazione è già prodotta e letta da Android (`:82-86,199-213`).

## Il collo di bottiglia

1. `simulate::run`/`step` sono privati (`ds-match/src/simulate.rs:89-107,122-194`): l'API pubblica (`ds-match/src/lib.rs:47-61`) accetta solo un flusso precaricato prima di `simulate_*`. Non si può dare un ordine al tick che si sta guardando.
2. Le due GUI giocano una partita amichevole non-keyed, seed 42 (`gui.rs:574`, Android `lib.rs:83`), non quella della carriera: collegare gli ordini a quella non cambierebbe la carriera.
3. `MatchSave::replay()` non è keyed (`ds-match/src/save.rs:220-232`): rigiocare una partita di carriera può divergere anche con input corretti.
4. `ds-coach` accetta solo `coach.lineup` come input di stagione (`ds-coach/src/lib.rs:425-427`): cambi e ordini dati dal vivo non sopravvivono a salva/carica.
5. I controlli esistenti sono decorativi: 6 bool e 2 transizioni su desktop (`gui.rs:2435-2521`), `quick[i]` su Android (`lib.rs:400,402,546`), trascinamento che tocca solo `self.formation` (`gui.rs:2091-2126`).

## I passi, in ordine

Ogni passo si chiude con la sua prova; il successivo non parte prima (GAME.md §"L'ordine di lavoro"). Nessun numero nuovo e nessuna taratura: A5-bis vale anche qui.

### 0. La scelta di confine — prima di scrivere codice

Due strade per "live":

- **A — precarico datato:** si costruisce il flusso di ordini prima di `simulate_*`, con i tick futuri. Già possibile, zero bump, ma non è live: il manager riguarderebbe una partita già calcolata, con ordini che non possono reagire a quello che vede.
- **B — API tick-per-tick (raccomandata):** si rende pubblico uno `step` o una coda di ordini pendenti sul contesto, e il tick dell'ordine è il playhead. È l'unica strada che soddisfa "le scelte influenzano la partita che sto guardando".

Con LUNA e partita vera: il dito è il fischio, il pallone morto, il minuto e il compagno che il manager vede; la luna è lo stesso giocatore che riceve l'intenzione e sceglie COME eseguirla. Niente clamp sulle scelte, nessun ordine che modifica una caratteristica. Da registrare come DD-113 in `STATE.md` con trailer nel commit.

**Prova:** la scelta è scritta, con la sua motivazione, prima di qualsiasi diff.

### 1. Il contratto tick-per-tick in `ds-match`

Esporre una via pubblica per avanzare di un tick e accodare `Instruction { tick, order, channel }` senza toccare la semantica di consegna: stessi canali ADR-068, stessa regola `i.tick < tick` (`bench.rs:496-535`), stessa fase di `Bench::run`. `simulate_*` resta il percorso di default e identico.

**Prova:** golden L0/L1 invariati; gemello `an_order_given_while_watching_reaches_the_next_tick` (stessa scena, cambia solo il tick dell'ordine). Se la consegna resta identica **nessun bump di `SIM_VERSION`**; se cambia, bump + golden + semi + misura `ds-reference` e ADR, come da regola.

### 2. La porta GUI → modello, senza sporcare la vista

ADR-055: la vista non scrive nella simulazione. Quindi `ds-gui-view` espone solo il tick del playhead (`view.rs:117-119`) e un evento "scelta" verso l'host; l'host costruisce l'`Instruction` e la passa all'engine. Il tick è l'indice del record, **non** `mm:ss`: il tempo televisivo è relativo, il tick è assoluto (18.000 = 30').

**Prova:** un test d'integrazione che dia un ordine al tick del playhead e ritrovi lo stesso `EventType::Instruction` nel record.

### 3. La GUI guarda la partita della carriera

Aggiungere a `MatchView` un costruttore che consumi `(records, result)` già keyed da `Watch::recorded()`, invece di `from_match(&Match, seed)` non-keyed. Le due GUI passano dalla partita amichevole seed 42 alla partita della carriera. Nessun motore toccato.

**Prova:** squadre, risultato e cronaca della finestra partita coincidono con `Career::watch` per lo stesso seme e le stesse scelte.

### 4. L'undici e la formazione prima del fischio

Collegare la lavagna a `Career::give_lineup(places, block, width)`; la proposta del vice resta il punto di partenza (`proposal()`), il manager la cambia, l'input è datato come oggi. Rimuovere energia `75` e media `6.5` inventati (`gui.rs:2288-2289,2427-2431`): si mostrano solo fatti della carriera o la fascia di stima.

**Prova:** due carriere con lo stesso seme e la stessa formazione danno lo stesso hash; il salvataggio riporta lo stesso undici.

Il calendario nella barra apre la giornata e la scheda di allenamento: la seduta scelta per quel giorno deve diventare un input datato per `ds-week` (oggi le sedute sono fisse da `balance/sessions.json`, `L1.md:180`), altrimenti resta un pannello decorativo.

### 5. Istruzioni, transizioni e cambi live

Collegare i controlli **già disegnati** — 6 istruzioni rapide, 2 transizioni, panchina — a `Order::Quick`, `Order::Transitions`, `Order::Board`, `Order::Substitute`. Le voci non ancora mappate a un'intenzione leggibile (per esempio "palla lunga sulle punte" e "perdere tempo", ADR-059 nota del 2026-11-16) **non si disegnano**: meglio sei scelte vere che otto pulsanti muti.

**Prova:** un ordine dato al 30' e un cambio dato alla prima interruzione si rigiocano identici; test gemello sullo stesso giocatore disciplinato/indisciplinato (ADR-059 §4).

### 6. Il feedback: la cronaca dice cosa è successo e chi ha ricevuto

Sostituire le 10 righe fisse di `gui.rs:2578-2613` con la narrazione già in `MatchView`, ordinata per importanza, e mostrare chi ha ricevuto l'ordine (ADR-059 §7, ADR-068). Anteprima al maintainer prima di qualsiasi cambio visivo (`GUI-DESIGN.md:5`).

**Prova:** ogni riga della cronaca corrisponde a un evento del record; nessun testo inventato.

### 7. Persistenza e replay

Aggiungere all'input di stagione un kind per ordini/cambi con tick (oggi solo `coach.lineup` è accettato), con `state/restore` del plugin; rendere keyed anche il replay di `MatchSave` se serve riprodurre partite di carriera. `SEASON_VERSION` solo se cambia il comportamento della stagione.

**Prova:** salva/carica a metà partita → si rigioca lo stesso finale; dieci stagioni con lo stesso hash.

### 8. Desktop e Android, due gusci, un solo modello

**Desktop:** correggere il rettangolo della vista (`view.rs:257-262` ignora `rect.min`: campo e HUD partono dall'angolo del pannello); aprire la partita in un frame tablet con i comandi integrati nella cornice — play/pausa, velocità, telecamera, panchina, istruzioni — non in una strisciolina sotto il campo; salvare layout/tema, aggiungere scorciatoie da tastiera, togliere o marcare i pannelli con numeri finti.

**Android:** GUI separata, un solo guscio orizzontale per partita e settimana (la partita **solo in orizzontale**), controlli integrati in modo coerente con l'interfaccia Android. I layout e gli host restano separati; condividono solo `ds-gui-view`, la registrazione e il percorso degli input — non le copie divergenti di oggi (temi 3 vs 1, istruzioni 6+2 vs 6, cronaca solo Android). Tab e cassetto diventano interattivi, touch target 48 dp, back e safe-area gestiti. L'alto contrasto sta nelle impostazioni del menu, non nei temi. FM Mobile è metro di **densità, gerarchia e velocità delle decisioni**, non modello da copiare (ADR-002):nessun nome, icona o schermata presa dal gioco esistente. Le anteprime sono separate: desktop su `127.0.0.1:8080`, Android su `127.0.0.1:8081`, ognuna con il proprio `index.html`.

**Prova:** anteprime approvate; `cargo test --workspace` verde; la stessa partita con lo stesso seme sui due host.

### 9. Il gate delle due alpha

Nessuna release prima di: C2 verde (build, clippy `-D warnings`, test, fmt, `ds-test-runner`, gates), golden anche su ARM64, replay con ordini identico, nessun pulsante o menu decorativo, anteprime dei cambi visivi approvate, e — solo per l'alpha Android — APK firmato con versionCode e CI che lo produce (oggi la release impacchetta solo desktop, `.github/workflows/release.yml:54-69`).

## Decisioni e domande

Il maintainer, 2026-11-28: è d'accordo sul resto — pannelli senza dati veri fuori dall'alpha, guscio come descritto in `GUI-DESIGN.md`, Android separato con partita solo in orizzontale, alto contrasto nelle opzioni.

Restano da confermare esplicitamente prima di partire:

1. Confermi la strada **B** (API tick-per-tick)? La A non è un gioco live.
2. Confermi che l'alpha mostra la partita della carriera, non la partita amichevole seed 42 di oggi?
