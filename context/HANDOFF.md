# Passaggio di consegne: continuare il lavoro senza Claude Code

**Cos'è.** Le istruzioni per un operatore (opencode o un'altra IA) che continua il lavoro quando Claude Code non c'è (token finiti, sessione chiusa). Si legge insieme a `CLAUDE.md`, `context/RULES.md` e `context/STATE.md`; il prompt per presentarsi è `context/NEW-AI-PROMPT.md`, ruolo "operatore". Claude Code lo tiene aggiornato a ogni passo; l'operatore aggiunge la sua riga al registro in fondo.

## 1. Chi scrive su `main`

Un solo scrittore alla volta (decisione O). Quando Claude Code non c'è e il maintainer lo dice, **l'operatore è l'unico scrittore su `main`**. Quando Claude Code torna, legge il registro in fondo e `git log`, e riprende lui. Finché Claude Code lavora, l'operatore indaga e prova soltanto (il protocollo dei checkpoint, sotto).

## 2. All'inizio di ogni sessione

1. `git status` e `git log --oneline -5`: lavoro non committato si verifica (C2) e si chiude prima di altro.
2. Leggi `context/STATE.md` (il bookmark "Last commit verified", "Dove siamo", il **Prossimo**) e la coda qui sotto.
3. Se un altro agente compila nella stessa cartella, usa una cartella di build tua: `CARGO_TARGET_DIR=target-<nome>` (altrimenti Windows blocca l'eseguibile dei test, errore LNK1104).

## 3. Le regole che non si violano (in breve; il testo vero è in `CLAUDE.md` e `RULES.md`)

- **C2 verde prima di ogni push:** `cargo build --release`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `bash context/scripts/session.sh check changed` (solo i test che guardano i file toccati; un modulo condiviso, un altro crate core o `Cargo.toml`/`Cargo.lock` scelgono la suite intera), `cargo run --release --bin ds-test-runner -- --check --seed 42`, `bash context/scripts/gates.sh`. `session.sh close` li fa in ordine; il testo vero è `RULES.md` C2.
- **A5-bis:** mai scegliere un numero guardando la metrica. **Una metrica fuori banda è un bug da trovare**, nel modo in cui un giocatore vede, pensa, si muove, o in come si applicano le Leggi, o nella misura stessa. L0 si chiude davvero a 22 su 22 (maintainer, 2026-11-24).
- **Mai cambiare la soglia di un test esistente.** Se un guardiano scatta dopo una correzione, è un indizio: si indaga e si scrive, non si allenta (l'esame del 2026-11-24 l'ha fatto: è l'errore da non ripetere).
- **Niente dadi** (ADR-035), niente `f64::powf`/`powi` (non deterministici fra piattaforme: `ds_core::dmath::powf`), il caveau chiuso (ADR-112: le caratteristiche le legge solo l'attore in `ds-orchestrator`).
- **Commit in due passi:** prima il lavoro *senza* `context/STATE.md` (con `Delegated-Decision: DD-n` se c'è una decisione delegata, e `Co-Authored-By`), poi il commit del bookmark che porta "Last commit verified" a quell'hash, con il trailer `Verified:` di `RULES.md` C4 (`C2-green`, `C2-ridotto` o `C2-not-run (<motivo>)`; `docs-only` non è un valore ammesso). Un commit che tocca `RULES.md` porta `Rules-Audit:`. Niente force-push, niente tag. Se il push è rifiutato perché su `origin` c'è un commit nuovo (il maintainer modifica dal sito), si ribasano i propri commit non pubblicati: `git reset --soft HEAD~1` (il bookmark), `git stash` di STATE.md, `git rebase origin/main`, `git stash pop`, bookmark rifatto con l'hash nuovo.

## 4. La coda, in ordine di priorità

**Ruoli.** *Con Claude Code attivo:* Claude Code è l'unico su `main`; l'operatore lavora nel suo worktree `calciovero-oc` su un ramo `fix/<nome>`, una causa per `SIM_VERSION`, rapporto in `target/opencode-run.txt`, e Claude Code porta le patch in `main`. *Con Claude Code fermo* (token finiti, lo dice il maintainer): l'operatore è l'unico scrittore, con [`context/prompts/OPENCODE.md`](prompts/OPENCODE.md); ogni commit una riga in [`context/REVIEW-QUEUE.md`](REVIEW-QUEUE.md), da cui Claude Code riparte (`context/prompts/CLAUDE-RESUME.md`). La coda precedente (rami A0-A9, B0-B, fino al SIM 250) è in [`captures/HANDOFF-QUEUE-ARCHIVE-2026-12-01.md`](captures/HANDOFF-QUEUE-ARCHIVE-2026-12-01.md).

**State on 2026-12-01 (evening):** engine SIM 260; the causes of the metrics are now in `L0-CALIBRATION.md` ("The four uncovered as effects", "Where the play lives", "The receiver's room", "The tactic as a cause"): the passer imagines the opponents faster than the engine makes them and passes forward half as often as a real player; the choice of model on the imagined run (acceleration) is the maintainer's. L0 at SIM 260: 24 of 24 metrics comparable (DD-128), 21 covered with the envelope (`L0-CALIBRATION.md` §260); season SEASON 13. L1: the coach's rings 1-7 (the 7th, the agenda, ADR-129). The away advantage is closed (SIM 251-253); the hidden-dice audit fixed the header (SIM 254) and the air play (SIM 255).

1. **L0, le quattro scoperte** (cross, duelli aerei, rimesse, spazzate): una causa sola, il gioco non va sulle fasce e la palla alta si gioca poco (circa 21 palloni alti a partita contro 157 reali; angoli crossati il 17%). È DD?-G in `STATE.md` (il valore di uno spazio, ADR-052 §3): (a) poi (b), bloccati su due misure scritte in `L0-CALIBRATION.md` ("The aerial duels ..."): i dati di tracking per (a), la probabilità che un pallone messo in area diventi un tiro per (b). Nessun numero si sposta (A5-bis).
2. **L1, il realismo della stagione** (decisione Y, `ds-standings --example season_realism -- 42..44`): 1 su 6 dopo SIM 255 (pareggi in banda; trasferta 34,5% contro 31,3%, gol 2,36 contro 2,77). I gol a partita sono di L0 (punto 1). Manca la classifica marcatori: nessuna fonte reale multi-stagione in repo (openfootball non ha i marcatori; Wyscout è una stagione sola).
3. **L1, l'agenda** (ADR-129): fatte l'API (`Career::agenda`, `run_until`) e la Posta della GUI desktop; da fare la stanza Android, lo stile dichiarato dell'assistente (principio 2), il riassunto delle settimane saltate (principio 9), le spiegazioni della prima volta (principio 10).
4. **L1, gli anelli aperti:** il piano sull'avversario stimato (seconda metà dell'anello 6); gli infortuni accesi quando `muscle_limit` ha la sua fonte verificata (ADR-125); il momento dei cambi dalle radici dell'allenatore (ADR-127).
6. **GUI, the Exact experiment** (maintainer, 2026-12-01: "exact mi piace molto come filosofia"): [expo/exact](https://github.com/expo/exact), a Rust framework for native apps (Contract for the views; a Rust data source `DataSource::query(source, args)` with long-lived state; a deterministic clock; a verification driver with screenshots). Pre-1.0. Prototype outside the repo, in WSL `~/cv-agenda` (created with `exact new --rust --with linux`; English first, Italian as a later translation): `ds-career`'s `Career` as the data source (agenda, table, accept the proposal, continue), the agenda view in Contract. The data source compiles against Exact's runtime with no change to the game. To verify: the Linux build, a headless screenshot and taps, then a GPU canvas replaying a recorded match (Android too). egui stays the reference GUI until the maintainer decides, by written criteria (an ADR proposed when the prototype is done); proposed alongside: a framework-neutral screens layer in the core (typed snapshots and commands), so that egui and Exact are thin adapters.
5. **Audit:** dadi occulti nei meccanismi non ancora passati (spareggi per ordine di elenco, scelte dipendenti dal sistema di riferimento, numeri senza fonte), ciascuno con gemello e SIM.

## 5. Le procedure provate

**Un cambio di comportamento del motore (un SIM).**
1. La correzione e un test di guardia.
2. `SIM_VERSION` + 1 in `L0-match/crates/ds-match/src/save.rs`.
3. I golden: `cargo test --release -p ds-match --test suite -- golden_l0` fallisce e stampa `left:` (il nuovo) e `right:`; si copia `left` in `EXPECTED`, `EXPECTED_INSTRUCTED` (`tests/cases/golden_l0.rs`).
4. I semi: `cargo test --release -p ds-match --test suite -- --ignored cup_seed_scan` dà il primo seme di coppa con i rigori (`CUP_SHOOTOUT_SEED` in `tests/support/mod.rs`, `SHOOTOUT_KICKS_SEED` in `tests/cases/extra_time.rs`; dal SIM 204 serve la scansione fino a 342); poi il golden di coppa `EXPECTED_CUP` dal suo `left`. `LEVEL_AT_90_SEED`, `DECIDED_AT_90_SEED` (`extra_time.rs`) e `HEADER_OFFSIDE_SEED` (`tests/cases/audit_fixes.rs`): il primo seme da 42 in cui l'amichevole è pari, decisa, ha un colpo di testa in fuorigioco fischiato (una sonda in `tools/ds-reference/examples/`, da non committare).
5. La misura (dal SIM 246 il riferimento è il bundle di più fonti, DD-121/122/123): prima `ds-reference bundle --manifest L0-match/reference/bundle.json --out <target>/bundle-flat.json` (con il manifest nudo il lato reale è vuoto), poi `ds-reference compare --reference <target>/bundle-flat.json --seeds 42..101` (circa 24 minuti con l'envelope) e la stagione `--seeds 42..421 --no-envelope`; il conteggio va sempre in due colonne, Mid/Normal ed envelope.
6. I documenti: la voce in `L0-match/CHANGELOG-SIM.md`; "La misura del N" in `context/plans/L0-CALIBRATION.md` con la tabella "metrica | fuori banda | causa | bug o taratura"; la riga in STATE "Dove siamo" e la riga DD; il ✅ in `CODE-AUDIT.md`.
7. Il golden piccolo della stagione cambia anche lui (`L1-season/crates/ds-standings/tests/season.rs`, `SMALL_GOLDEN`).

**Un cambio della stagione.** `SEASON_VERSION` + 1 (`L1-season/crates/ds-season/src/lib.rs`), la voce in `L1-season/CHANGELOG-SEASON.md`, `SMALL_GOLDEN` dal suo `left`. La Serie A intera: `cargo test --release -p ds-standings -- --ignored the_first_series_is_played_whole --nocapture` (circa 14 minuti).

## 6. Trappole incontrate

- `cargo fmt` riformatta: prima di sostituire un pezzo di codice, rileggilo com'è ora.
- Clippy pedantico: il primo paragrafo di un commento doc è breve; i confronti di `f64` con `total_cmp`; `needless_collect` va permesso dove la raccolta è il parallelismo (`ds-matchday`).
- `PlayerLatents` non ha `Debug` né confronto (S6): nei test si confrontano i valori uno per uno, con `to_bits`.
- Le partite di `ds-demo` non sono quelle delle fixture di `ds-reference`: per indagare sulla misura, usa le fixture (`ds_fixtures::match_fixture`).
- Le sonde nella cartella `tools/ds-reference/examples/` restano fuori dal commit e senza avvisi di clippy (`#![allow(clippy::all, clippy::pedantic)]` in testa).

- **Il demone di Gortex può cadere** (2026-12-01: `daemon not reachable`, poi una chiamata MCP rifiutata per sessione azzerata). Verifica con `gortex daemon status`; se è giù, il maintainer permette di riavviarlo con `gortex daemon start` (in background: resta in primo piano finché vive). Le esclusioni dell'indice per questo repo (i backup delle anteprime, `.opencode/`) sono nella configurazione globale di Gortex (`gortex config exclude list`), non nel repo; il `_runtime` delle anteprime resta indicizzato per scelta del maintainer, e i suoi 3 contratti WebSocket orfani sono falsi positivi.

## 7. Il protocollo con Claude Code presente

Dal 2026-11-25: il ciclo a oltranza di [`context/prompts/OPENCODE-LOOP.md`](prompts/OPENCODE-LOOP.md). Claude Code scrive gli ordini in `target/opencode-orders.md`; l'operatore appende i rapporti in `target/opencode-log.md`, uno sotto l'altro. Il vecchio scambio a checkpoint (`claude-checkpoint.txt`, `opencode-run.txt`) è superato. **L'operatore non scrive né pusha su `main` mentre Claude Code è attivo** (RULES C1, decisione O): il 2026-11-29 tre commit su `main` sono arrivati da opencode con trailer sbagliati; non si ripete. Ordini riscritti il 2026-11-29 per SIM 248 (misura della stagione, unità delle fonti, statistiche per giocatore, fattibilità di DD-123).

Claude Code scrive `READY <n> <hash>` in `target/claude-checkpoint.txt`; l'operatore prova quel commit nel suo worktree `C:\Users\liraan\calciovero-oc` e scrive il rapporto in `target/opencode-run.txt` (`RUN <n>`). `BUSY`: aspetta. `STOP`: fermati.

## Registro

| Data | Chi | Cosa | Commit |
|---|---|---|---|
| 2026-11-24 | Claude Code | SIM 203-204 (10 su 22); L1 passi 1-4, primi anelli di 5 e 6; mondo modificabile; pulizia della documentazione; questo file | `db5221b` |
| 2026-11-24 | Claude Code | SIM 205 (T29 chiuso); l'esame di opencode (7/10: buona disciplina, si ferma alla prima causa, aveva allentato una soglia); la regola sulle soglie | `19050bd` |
| 2026-11-24 | Claude Code | il SIM 206 come patch per l'operatore (L0 a opencode, maintainer); L1 passo 7, primo anello (la disciplina) | `be3273b` |
| 2026-11-24 | Claude Code | L1 passo 5, secondo anello (il posto umano, l'adattabilità, DD-70); il passaggio all'operatore unico scrittore: `prompts/OPENCODE.md`, `REVIEW-QUEUE.md`, `prompts/CLAUDE-RESUME.md` | `1275a83` |
| 2026-11-24 | Claude Code | pulizia (file, rami, worktree); lo studio dell'allenatore; la stagione piccola giocata una volta nei test | `aa0cfd1` |
| 2026-11-24 | Claude Code | decisione BM; la disciplina sul testo del CGS (`0984db5`); l'anello 1 dell'allenatore | `cc9748a` |
| 2026-11-24 | Claude Code | l'anello 2 dell'allenatore, la rotazione | `c2a1f2a` |
| 2026-11-24 | Claude Code | la settimana, primo anello (`ds-week`) | `f95fc57` |
| 2026-11-24 | Claude Code | decisione BN; `ds-career`, `Season::input` | `969c35b` |
| 2026-11-24 | Claude Code | decisione BO; `Career::watch`; la catena Android installata | `89902d5` |
| 2026-11-25 | Claude Code | SIM 206, il dribbling è superare l'uomo (dal rapporto 15 di opencode); la GUI BP sul ramo `feat/career-gui` | `1dfb1ea` |
| 2026-11-25 | Claude Code | SIM 207, T9: autogol in banda (0.90 → 0.23); 12 su 22 | `3980dd4` |
| 2026-11-25 | Claude Code | SIM 208, il recupero della Regola 7.3: 14 su 22; il 209 (lancio lungo) aspetta una scelta (RUN 17) | `89de419` |
| 2026-11-25 | Claude Code | SIM 209, il colpo di testa sotto zero (RUN 18) | `3d9d845` |
| 2026-11-25 | opencode | SIM 210 (A0): il lancio guarda un passo avanti; golden e semi rigenerati; misura 12 → 10 su 22 | `4a97817` |
| 2026-11-25 | opencode | SIM 211: il rimbalzo dopo un blocco non torna subito a chi ha giocato; golden, semi, guard; misura 9 su 22 | `b619af3` |
| 2026-11-25 | opencode | SIM 212: infortunio e cambio forzato sono un solo recupero; golden, semi, guard; misura 9 su 22 | `8bf5962` |
| 2026-11-29 | Claude Code | SIM 248 misurato (42..101: 16 su 20 con l'envelope, 13 su 20 Mid/Normal); merge di `gui/refine-egui-studio`, `docs/gui-renders`, `feat/sql-stats-archive`; T12 chiuso nei documenti; DD-123 (la stagione 2017-18 rigiocata); il loop di opencode riavviato con ordini nuovi; questa pagina corretta (C2 e trailer) | vedi `git log` |
| 2026-11-30 | Claude Code | loop notturno, giro 2: ADR-125 (anello 4 dell'allenatore, gli infortuni fra le partite, DD-124), soglia non fissata finché la fonte non è verificata; opencode al lavoro sull'ordine 1 | `a36be57` |
| 2026-11-30 | Claude Code | ADR-125 meccanismo: `ds-body` rompe il muscolo a fine giornata (peso 0,5 + `injury_proneness` letto in `ds-orchestrator`), `Injury`/`Recovered`, allenatore e carriera lasciano fuori gli infortunati; spento finché `muscle_limit` resta null; 4 gemelli, 743 test | `c07b9cf` |
| 2026-11-30 | Claude Code | RUN 105 bug 1 corretto (`count_by_actor`: il passaggio intercettato è di chi passa, guard `an_intercepted_pass_is_the_passers`); README alla misura SIM 248 e 744 test; i DD? A-E dei RUN 102-106 scritti in `STATE.md` per il maintainer | `74a7741` |
| 2026-11-30 | Claude Code | DD?-A..E filtrati con partita vera, LUNA e FM e riscritti in `STATE.md` (A per metrica: aerial tradotto dalla definizione, ground non confrontabile, rimesse e spazzate non scusate dalle unità; B dopo gli ordini 9 e 8; C a entrambi; D con formazioni imposte; E solo fatti fisici); ordini di opencode riordinati 9, 8, 7 | `9735c6d` |
| 2026-11-30 | Claude Code | ordine 9 analizzato da Claude Code (opencode chiuso): le rimesse mancanti vengono dal contrasto (13,39 reali contro 0,10) e dal tocco (8,41 contro 0); la palla vive lontano dalla linea (entro 10 m 30,5% reale, 10,7% motore) e il contrasto vinto non sposta mai la palla; DD?-F per il maintainer; nessun numero toccato | `18eafeb` |
| 2026-11-30 | Claude Code | ADR-126 (DD-125): il contrasto vinto colpisce la palla, non la consegna (reale: dopo un contrasto vinto il prossimo è un compagno 53%, il vincitore 37%); passaggio verso la fascia dall'interno 2,3-5 volte più raro del reale, causa in `space_value` (DD?-G); da implementare ADR-126 | `7791a6c` |
| 2026-11-30 | Claude Code | SIM 249 (ADR-126): il contrasto vinto colpisce la palla; golden e semi rigenerati (coppa 58, pari 45, rigori 58, testa 42); misura 42..101: 16/20 envelope, 12/20 Mid/Normal (angoli 6,62 appena sotto, non toccati); spazzate 21,70, rimesse 22,42; resta DD?-G | `19d1b78` |
| 2026-11-30 | Claude Code | ADR-127 (DD-126, anello 5): la squadra porta il suo allenatore, che legge la fatica arrotondata dalla sua radice `coach_reading` e scioglie la parità col giallo; il minuto resta la tabella reale; da implementare | `6650390` |
| 2026-11-30 | altra sessione Claude | `0ebcd37`/`bbb8f84`: DD-1 chiuso senza codice, `CREDITS.md` tradotto, fonti a pagamento sospese; scritti su `main` da un'altra sessione (trailer `Verified: docs-only`, non C4), pushati con l'ok del maintainer | `bbb8f84` |
| 2026-11-30 | Claude Code | SIM 250 (ADR-127, DD-126): l'allenatore in panchina legge la fatica con la sua `coach_reading` e a parità toglie l'ammonito; golden L0 invariato, stagione SEASON 12; ADR-128 (DD-127, anello 6: i tiratori nominati prima della partita); i file di opencode lasciati su `main` parcheggiati in `C:/Users/liraan/opencode-parked-2026-11-30` | `34a4066` |
| 2026-11-30 | Claude Code | decisione del maintainer: L0 si chiude a 24 su 24 metriche (le 4 non confrontabili rese confrontabili con la definizione della fonte); `CLAUDE.md` e il Plan di `STATE.md` allineati | `e060292` |
| 2026-11-30 | Claude Code | `STATE.md` ripulito: "Where we are" ridotto allo stato attuale (SIM 250, L0 24/24, anelli L1, DD aperti, loop), il diario fino a SIM 248 archiviato in `captures/STATE-ARCHIVE-2026-11-30.md` | `fec4af9` |
| 2026-11-30 | Claude Code | strumento del realismo di stagione (decisione Y): `season_realism` contro 11 stagioni reali di openfootball; prima misura 1 su 6, le trasferte vincono il 50% (reale 31%): asimmetria da cercare come bug | `23bef0d` |
| 2026-11-30 | Claude Code | ADR-128 implementato (SEASON 13): i tiratori designati dall'allenatore; trovato un bug grave di L0: nelle amichevoli la trasferta vince 104 a 59 e segna il 49% in più (sonda `home_away_probe`); in caccia | `e86ac8d` |
| 2026-11-30 | Claude Code | SIM 251: ogni squadra si dispone nel proprio sistema di riferimento (`shape::place`; la casa giocava specchiata, i suoi uomini di sinistra a destra); golden e semi rigenerati (coppa 52); misura 42..101 16/20 envelope, 12/20 Mid/Normal | `5e25189` |
| 2026-11-30 | Claude Code | SIM 252: lo spareggio dello smarcamento non legge più la coordinata assoluta (`TeamView::act_target`; i difensori di casa si smarcavano sulla propria linea di porta); squadre identiche ora 14 a 14, gol 67 a 66; angoli coperti, 13/20 Mid/Normal; golden e semi rigenerati (coppa 49, testa 43) | `89aa6e3` |
| 2026-11-30 | Claude Code | merge di `gui/android-shell` (le stanze Android, decisione BP); dal branch `throwins-analysis` di opencode preso solo il test dell'angolo; le due sonde di opencode lasciate in main spostate nel suo worktree; audit della repo: `nearest_to_point` rimosso (codice morto), README al SIM 252 | `d6d3ea7`, `cd60a71` |
| 2026-12-01 | Claude Code | SIM 253: i corridoi letti dalla sinistra di chi attacca (`offball::corridors_from_his_left`) e il passaggio a un uomo uscito va avanti nella direzione di chi passa (audit B1, B2); golden e semi rigenerati | `72ffb07` |
| 2026-12-01 | Claude Code | DD-128: ogni metrica misurata con la definizione della sua fonte (cross su azione, intercetti, recupero dall'ultimo gesto, aerei di openplay ×0,5, openplay fuori dalla verità per contrasti/cross/intercetti); 24/24 confrontabili, 20/24 coperte | `e3ad9aa` |
| 2026-12-01 | Claude Code | duelli aerei: il motore gioca ~21 palloni alti contro ~157 reali, angoli e rinvii giocati sul sicuro (sonde `restart_kick_probe`, `wyscout_aerials.py`); le 4 scoperte aspettano DD?-G, bloccato su due misure scritte in L0-CALIBRATION | `d331339` |
| 2026-12-01 | Claude Code | audit dei dadi occulti: nessun RNG in gioco; SIM 254, il colpo di testa sente solo la pressione degli avversari (`header_pressure`); misura 20/24 envelope, 17/24 Mid/Normal | `7219d78` |
| 2026-12-01 | Claude Code | SIM 255: un duello aereo solo tra le due squadre, il pareggio esatto in aria a chi è più vicino al pallone; solo `aerial_duels` si muove (4,92 -> 3,67: un quarto erano due compagni) | `7c75733` |
