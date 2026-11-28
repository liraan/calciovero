# Indagine read-only: fallacie logiche nelle quattro righe fuori banda (28 novembre 2026)

**Scopo.** Il maintainer ha chiesto di trattare `offsides` 6,77, `shots_on_target` 13,18, `throw_ins` 22,10 e `aerial_duels` 9,53 (SIM 233, misura 42..101) come **possibili bug**, cercando l'errore di logica nel codice che li genera, non una nuova fonte e non una taratura. Questa nota è il rapporto finale di quattro indagine parallele, tutte **read-only**: nessun file del motore, golden, semi, `SIM_VERSION` o misura è stato toccato.

**Metodo e filtro.** Ho seguito la catena emittente → evento → conteggio (`tools/ds-reference`) per ogni metrica e verificato personalmente sul codice le affermazioni decisive, citando `file:riga`. Filtro LUNA obbligatorio: il **dito** è l'evento, la geometria, il contatore di tick; la **luna** è lo stesso giocatore/processo, con identità e capacità cognitive, psicologiche, fisiche e tecniche, che legge la scena e sceglie **come** eseguere. L'agency sta nel come, non in quale gesto; non si aggiungono clamps, raggi, finestre o opzioni per inseguire una riga (A5-bis, preferences-010). Legittimi solo i gate di percezione (ADR-062) e le regole del gioco.

**Stato del disco.** Durante l'indagine `HEAD` è passato a SIM 233 (`8770141`, bookmark `bbf8825`). Al momento della scrittura ci sono **nove file modificati non committati**: SIM 234 in `ds-orchestrator/src/read.rs` (forecast del blocco sul tiro letto dalla potenza del singolo calcio, con test `a_placed_shot_meets_the_blocker_the_strong_shot_outruns`), più `ds-match/src/save.rs`, `CHANGELOG-SIM.md`, `STATE.md`, golden L0 e test (`audit_fixes.rs`, `extra_time.rs`, `golden_l0.rs`, `support/mod.rs`, `season.rs`). Non sono miei e non entrano nella misura SIM 233 qui esaminata; possono muovere `shots_on_target`.

## Sintesi

| Metrica | Verdetto | Fallacia trovata | impatto sulla riga | Azione minima |
|---|---|---|---|---|
| `offsides` 6,77 | **Non è un bug del generatore** | Due violazioni minori di Law 11 (esenzione sulle riprese; due definizioni di "linea") + cause a monte già note | Nessuna spiega +1,03 DS; RUN 101 chiude la geometria | Non toccare il fischio; bisecare SIM 222/225 se serve. Misurare le due eccezioni di Law 11 a parte |
| `shots_on_target` 13,18 | **Bug reale + limite dichiarato** | `form_wall` non forma il muro entro 9,15 m dalla porta, violando Law 13; il retropassaggio preso con le mani non è una scelta del portiere (ADR-122) | Il bug spiega il +2,85 rispetto al 228 (3,02 tiri in porta/m dagli indiretti, RUN 103) | Formare il muro sulla linea di porta; il 3,83 indiretti/m resta DD con fonte |
| `throw_ins` 22,10 | **Non è bug di emissione; è errore di scenario** | Il modello non porta la palla in fascia: uomo largo a ~10,35 m dal bordo con palla al centro e carry immaginato clampato; la spazzata in fascia è valutata come perdita certa | Coerente con ~20 rimesse mancanti: 2,11% di passaggi in fascia contro 20,3% Wyscout | DD di forma: slegare l'uomo largo dallo shift del blocco **con** palla; non toccare `out_of_play` |
| `aerial_duels` 9,53 | **Bug reale di percezione** | La gara per il pallone alto confronta la distanza del giocatore al **drop point** con la distanza dell'avversario alla **palla attuale**: due punti diversi | Spiega perché il secondo uomo non parte, non c'è contesa e il `Duel` non è emesso; divario ≈4× | Calcolare `loose_rival_cm` sullo stesso drop point; gemello che passi per `decide_off_ball` |

---

## 1. `offsides` — nessun bug nel generatore, due eccezioni di Law 11 minori

### Catena verificata

- `L0-match/crates/ds-match/src/plugins/referee.rs:489-533` — `mark_offside_at_pass`: azzera i marchi (`:496`), fissa `offside_played` (`:497`), consuma `restart_pass` (`:498`) ed esenta solo corner/rinvio/rimessa tramite `rules::offside_exempt` (`:499-501`). Costruisce `opponents_x` da `self.spatial.agent`, cioè **posizioni vere**, non percepite (`:511-516`) e marca i compagni del battitore con `offside_position` (`:517-530`).
- `referee.rs:284-300` — `offside_position`: `depth = |goal_x - x|`; `opp.get(1)` è il secondo avversario più vicino alla porta, **portiere incluso**; servono `in_their_half`, `depth(player) < depth(ball)` e `depth(player) < second_last`.
- Chiamate: `plugins/thought.rs:512` (passaggio), `thought.rs:1285` (tiro), `plugins/technique.rs:205` (colpo di testa).
- Fischio: `technique.rs:317-327` (aria vinta dal battitore e marcato), `technique.rs:1045-1053` (palla sciolta), `technique.rs:1066-1080` (ricezione del passaggio). Un solo evento `FreeKick { reason: "offside", offender, played_tick }` in `referee.rs:459-484` (`:476-482`).
- Dopo il fischio `set_pieces.rs:85-156` → `:48-66`: `pending = None`, marchi azzerati, `restart_pass = Some(FreeKick)`, `waiting`. Il passaggio non viene rigiocato.
- Conteggio: `tools/ds-reference/src/engine.rs:93-98` (+1 per `FreeKick` con `reason == "offside"`) contro `wyscout.rs:193-195` (`eventId 6`).
- Guard: `tests/cases/laws_hold.rs:293-341`, `tests/cases/audit_fixes.rs:126-178`, `read.rs:2224-2324`.

### Ipotesi scartate (con evidenza)

- `skip(1)` sul portiere: **non presente** in `referee.rs:511-516` né in `offside_position`; i `skip(1)` rimasti sono in `duels.rs:416` e `set_pieces.rs:278,292,764,822,830,849`. SIM 230/232 avevano già corretto i lettori del calcio.
- Doppio conteggio: una sola emissione e un solo `c.add` per evento.
- Posizioni percepite nel fischio: `read.rs:188-225` (`offside_to`) serve solo alla scelta del **passatore**; l'arbitro legge corpi veri. Conferma RUN 101.
- Entità invertita: `mark_offside_at_pass(:503-510)` usa la squadra del battitore, `call_offside(:469-473)` dà la ripartenza agli avversari, `technique.rs:1076` controlla `home(by)==home(id)`, `agent()` esclude gli espulsi.
- Gate post-hoc: nessuno; il fischio è geometria al `played_tick`.

### Due fallacie reali ma di portata minima

1. **Esenzione Law 11 persa sulle riprese.** Ho verificato `thought.rs:348-350`: `if !matches!(chosen, ChosenAction::Pass { .. }) { self.restart_pass = None; }`. Quindi un tiro o una spazzata giocati direttamente da angolo/rinvio azzerano `restart_pass` *prima* che `play_shot` (`thought.rs:1285`) o `play_clearance` (`technique.rs:440`) chiamino `mark_offside_at_pass`: l'esenzione di `referee.rs:499-501` non vale più. È una violazione di Law 11, ma serve un tap-in dopo tiro diretto da ripresa: rara.
2. **Due definizioni di "linea" nello stesso motore.** `state.rs:488-508` (`TeamView::last_line`) è l'ultimo difensore di movimento **senza portiere**, proiettato di `ahead_ticks` (SIM 192); alimenta `choose_offer_place` (`offball.rs:724,771-779`), `act_target` e `mate_ball`. Il fischio e `block_target` (`spatial.rs:965-966,987-999`) usano la second'ultima **con** portiere. Quando divergono, `last_line` è più indietro → farebbe **sotto**-fischiare, cioè ha il segno opposto all'eccedenza.

### Perché la riga resta fuori

RUN 101 (`L0-CALIBRATION.md:578-610`): 404/404 autori oltre la linea vera al `played_tick`, DS 2,36 contro 2,40 del referto — stessa distribuzione, sola traslazione; 295/404 (73%) erano regolari 3 secondi prima ed è la linea ad arretrare. Con 1172 passaggi/match contro 887 reali (DD-82) e le punte a 50 cm dalla linea (SIM 225), l'extra è coerente con volume e posizionamento, non con un errore di emissione. **Non c'è una fallacia logica che spieghi +1,03 DS nel generatore dell'evento.**

### Correzione minima (non attuata)

Se si vuole chiudere solo la violazione di regola provabile: in `thought.rs:348-350` non azzerare `restart_pass` prima di `play_shot`/`play_clearance`; lasciare che `mark_offside_at_pass` lo consumi come per il passaggio. Nessun numero nuovo. Guard a scena identica: stesso tap-in e stessa linea, cambia solo che il primo calcio arriva da un angolo invece che da palla in movimento. Cambio di comportamento → DD, `SIM_VERSION`, golden, semi, misura 42..101. Per la riga `offsides` andrebbe bisecato il contributo di SIM 222 e SIM 225, non toccato il fischio.

---

## 2. `shots_on_target` — conteggio pulito, ma il muro non esiste vicino alla porta

### Catena verificata

- Il passaggio al portiere è una scelta come le altre: `thought.rs:94-100` include il portiere in `teammates`; `state.rs:379-427` lo mette nella scena; `read.rs:1503-1525,1611-1615` crea `ChoiceKind::Pass(id)` per ogni compagno, senza costo o lettura della Law 12.
- Le mani sono una risposta forzata: `ball.rs:353-372` → `keeper.rs:116-167` (`resolve_save`) → `is_back_pass_to` (`keeper.rs:47-57`: `shot.is_none()`, `!restart`, `!throw_in`, `receiver == gk`, passatore compagno) → `call_back_pass_offence` (`keeper.rs:63-107`). ADR-122:66-69 dichiara esplicitamente che «non esiste ancora la scelta del portiere di giocarlo a piedi».
- Il punto è corretto: `keeper.rs:79-85` → `referee.rs:221-227` (`indirect_free_kick`); `laws.json:8` `goal_area_depth_cm = 550`; un solo evento `FreeKick` (`keeper.rs:97-105`).

### La fallacia: `form_wall` si arrende entro 9,15 m

Ho letto `set_pieces.rs:315-375`: `clear_the_spot` allontana gli avversari di `centre_circle_radius_cm = 915` (`laws.json:10`), poi chiama `form_wall`. In `set_pieces.rs:523-542`:

```rust
let distance_cm = f64::from(self.laws.law1.centre_circle_radius_cm);
...
if dist > range as f64 || dist <= distance_cm {
    return;
}
```

Il ramo `dist <= 915 cm` viene trattato come "muro impossibile": niente muro, niente `Cover`, niente `offball_due` (confronto `:588-614`). La **IFAB Law 13.2** dice l'opposto: *«all opponents must remain at least 9.15 m (10 yds) from the ball, unless they are on their own goal line between the goalposts»*, e la FAQ aggiunge che se l'indiretto è a meno di 9,15 m dalla linea di porta i difensori possono stare sulla propria linea di porta. Il motore non implementa l'eccezione.

Il caso è tipico del retropassaggio dentro l'area piccola: il calcio nasce a 5,5 m dalla linea, sempre entro 9,15 m. `shot_choice.json:5` dà `shot_range_cm = 3500`, quindi da 5,5 m il tiro è sempre un'opzione di altissimo valore; senza muro, `shot_clear`/`worth_of` (`read.rs:863-879`) non lo deprimono. Il test `a_free_kick_in_range_has_its_wall` (`set_pieces.rs:715-724`) copre solo 18 m e la metà campo: non vede il caso.

### Perché dà ~3 tiri in porta in più

RUN 103: 230 indiretti su 60 partite = 3,83/m; 196 primi calci dell'avversario sono tiri, 181 in porta = **3,02/m** (86% di precisione contro il 56,3% globale). Il salto 228→233 è 10,33 → 13,18 (+2,85), cioè l'intero eccesso. Il tiro è **nuovo**, non doppio: `set_pieces.rs:163-232` → `thought.rs:331-350,536-548,1183-1304` → un solo `Shot` in `fact.rs:134-154`; il gol del primo calcio è rifiutato dalla Law 10 (`ball.rs:217-235`). Il flag `on_target` e l'attraversamento usano lo stesso specchio (`lib.rs:607-616`, `calculator/laws.rs:51-53`), e la sottrazione dei blocchi in `engine.rs:42-127` è corretta (i blocchi di passaggio portano `pass:true`, `technique.rs:784,1205`).

### Verdetto e correzione minima

- Conteggio, flag geometrico, doppi eventi, punto del calcio: **corretti** (RUN 103, DD-92).
- 3,83 retropassaggi/match: **limite dichiarato** di modello (ADR-122:66-69) + passatore che non legge la Law 12: va a DD con fonte propria, non si calibra guardando la banda.
- Muro assente entro 9,15 m: **bug di lettura della Law 13**, causa meccanica dell'extra.

Correzione minima (non attuata): in `set_pieces.rs:540`, al posto del `return` per `dist <= distance_cm`, formare il muro sulla linea di porta riusingo `goal_half_width_cm`, `wall_cover_cm`, `BODY_RADIUS_CM` e la macchina `place_for_restart`/`Cover`/`offball_due` già presente in `:588-614`. Nessun numero nuovo, nessun clamp alle scelte. Guard: gemello con stesso spot a 5,5 m, stesso portiere e stessi difensori — prima muro vuoto, dopo uomini sulla linea di porta a coprire lo specchio non coperto dal portiere; mantenere il gemello a metà campo. Cambio di comportamento → `SIM_VERSION`, changelog, golden e misura 42..101.

---

## 3. `throw_ins` — emissione corretta, ma il modello non porta la palla in fascia

### Catena verificata

- Tick: `state.rs:1016-1041` salva `prev_ball`, muove palla e corpi, poi i controlli; integrazione in `spatial.rs:1309-1326` e `FineBall::tick_steps:320-349` (nessun clamp su y).
- Due call site d'uscita per tick: `state.rs:1032` e `plugins/technique.rs:1213-1239`, con `restart_if_out` che gira prima di `meet_ball_in_air`/`control_loose_ball` (`state.rs:1041-1045`).
- Regola geometrica `out_of_play` (`referee.rs:158-206`): palla intera (`r = BALL_RADIUS_CM`), **y prima di x**, lato `last.other()`, punto `x.clamp(100, length-100)`. Verificato.
- `last` = carrier → deflected → played → possesso (`referee.rs:699-726`); emissione `ThrowIn` solo se `call_restart` trova un battitore (`referee.rs:727-744`, `set_pieces.rs:85-156`, `restart_taker` a `:242-307`). Ho verificato che per `ThrowIn` il battitore è sempre `Some`: `set_pieces.rs:272-284` sceglie il wide/full back dalla stessa metà, con `map_or(nearest, ...)`.
- Conteggio: `engine.rs:91` contro `wyscout.rs:185-188`.

### Ipotesi scartate

- Geometria sbagliata: no (palla intera e precedenza y dichiarata, SIM 228/STATE.md:32). La questione centro/bordo di DD-94 riguarda il **punto** riportato, non il conteggio.
- Lattice che consuma il pallone: no. Tre RUN indipendenti: 1061/1061 (RUN 20), 0 uscite non fischiate (RUN 37), 1365/1365 (RUN 65).
- Riassegnazione a squadra sbagliata: no; il contatore conta il tipo di evento.
- Emissione come angolo/rinvio: no; angoli 7,67 contro 10,30 e rinvii 16,38 contro 17,15 sono in banda. Il deficit è solo su `throw_ins`.

### La fallacia: errore di scenario, non di regola

Il motore genera `ThrowIn` solo come effetto collaterale fisico di un calcio che finisce fuori; non esiste un gesto "manda fuori" da scegliere con LUNA (DD-94/RUN 87). L'uscita laterale può nascere solo da:

- la spazzata esplicitamente in fascia di `read.rs:1289-1311` (`out_cm = 300`), che però è valutata come **perdita certa** `ThoughtBalance::expected(0.0, 0.0, loss, risk_appetite)` a `:1301` — quindi è razionale non sceglierla finché restano alternative;
- l'errore di un passaggio quando la palla è **già** vicino alla linea.

Ma il modello non porta la palla vicino alla linea finché è al centro. Ho verificato `shape.rs:169-171` (in `ds-match`, non `ds-orchestrator`): `shift = (ball_y - width/2) * ball_side_shift_milli / 1000`; con `block.json:4-5` (`width_in_possession_cm = 4730`) e `role.width = 1000`, l'uomo largo sta a `(3700/2 + 4730/2) = 5765` cm, cioè **10,35 m** dalla touchline con la palla al centro, e scende verso il bordo solo quando la palla è già dalla sua parte. Inoltre `read.rs:529-532` clampta il punto di carry immaginato a `y ∈ [100, width-100]`: nemmeno la scelta di condurre può immaginare il fondo. Il drift del passaggio è `distance · error · contact · foot_side` (`lib.rs:873-902`): con un ricevitore a 10 m dalla linea l'errore non basta a uscire.

Misura storica (`target/opencode-log.md:30`): palla in fascia **2,93%** dei tick, passaggi che finiscono in fascia **2,11%**, contro **20,3%** di Wyscout. Con ~1172 passaggi/match, 2,11% dà ~25 passaggi larghi contro ~180 reali: il deficit di ~155 passaggi in zona fascia è coerente con ~20 rimesse in meno.

### Verdetto e correzione minima

Non è bug di conteggio né di `out_of_play` (tre RUN l'hanno smentito). È una **causa strutturale di modello**, intrecciata con DD-94/OI-100 (il referto registra l'interruzione, non l'azione) e con una scelta di forma che ha fonte dichiarata (Metrica, `block.json:16`). Non si chiude con un clamp né con un gesto "manda fuori" (A5-bis).

Correzione minima (non attuata), da sottoporre a DD: portare il pallone in fascia **prima** della scelta, slegando la posizione dell'uomo largo dallo shift laterale del blocco **quando la sua squadra ha la palla** — il ruolo `wide` già esiste e `shape.rs:171` lo legge da `role.width`; mantenere lo shift 0,27 solo per il blocco senza palla. Gemello a scena identica: stesso portatore, stessa pressione, cambia solo il lato del pallone; l'uomo largo deve restare a portata di passaggio. Alternativa più debole, solo percezione: rimuovere il clamp a `read.rs:531` sul carry immaginato. Misura 42..101, nessun valore preso guardando la banda.

---

## 4. `aerial_duels` — bug di percezione: la gara usa due punti diversi

### Correzione a una nota precedente

`research_notes/.../righe_fuori_banda.md:91` aveva scritto «38,14 righe Wyscout ÷ ~2 ≈ 19 contese». È un **doppio dimezzamento, sbagliato**. Ho verificato `L0-match/reference/serie-a-2017-18.json:5-8`: *«Wyscout records a duel once for each player; the count is halved to give one per contest»* e `L0-CALIBRATION.md:892-894`: 28.985 record ÷ 380 partite = 76,28 righe, dimezzate a 38,138. Quindi **38,14 è già contese/partita**; il divario vero è 9,53 contro ~38 (≈4×). `engine.rs:74-76` conta 1 `Duel{aerial:true}` per contesa: la stessa unità della banda. La nota è stata corretta.

### Catena verificata

1. Volo: `plugins/thought.rs:422-526` (loft/passaggio), `ds-orchestrator/src/lib.rs:824-927` (`resolve_pass`, `lift` a `:919`), `technique.rs:440-507` → `lib.rs:1002-1054` (`clear_loft` a `:1051`), `spatial.rs:1087-1098` (`set_ball_in_flight`), `state.rs:1027`.
2. Lettura del volo: `thought.rs:629-645` (`air_drop` = drop point a `height_ref_cm`), `thought.rs:782-838` (`against`), `thought.rs:947-997` (`loose_ball: Target` con `distance_cm`, `rank`).
3. Secondo uomo: `offball.rs:401-466` (`goes_for_loose_ball`), `offball.rs:387-396` (`first_to_it`), `behaviour.rs:95-100` (rank 0 sempre; rank 1 solo se `game_reading > 0,5 && first`).
4. Contesa fisica: `technique.rs:252-312` (`meet_ball_in_air`), `aerial_contenders` a `:50-119`, `lib.rs:699-738` (`aerial_reach_cm`, `resolve_aerial`).
5. Evento: `technique.rs:300-311` emette `Duel` con `aerial:true` **solo se** `contenders.len() > 1`. Verificato.
6. Conteggio: `engine.rs:74-76`.

### La fallacia: due punti di riferimento nella stessa gara

Ho letto `thought.rs:999-1004`:

```rust
loose_rival_cm: other.players.iter()
    .filter_map(|q| self.perceived(id, q.id))
    .map(|at| distance_squared(at, ball).isqrt())   // ball = posizione ATTUALE (thought.rs:610)
    .min(),
```

e `offball.rs:387-396`:

```rust
s.loose_rival_cm.is_none_or(|rival|
    ds_calculator::thought::ThoughtBalance::load().race(
        t.distance_cm.max(0) as f64, pace, rival.max(0) as f64) > 0.5)
```

`ball` è la posizione **attuale** (`thought.rs:610`), ma `t.distance_cm` è `distance_squared(me, d)` con `d = against = air_drop` (`thought.rs:788`, `:993`): il **punto di atterraggio**. Su un lancio da 30-50 m, `d` è a 30-50 m dal portatore mentre `ball` è sotto i suoi piedi. `race` (`ds-calculator/src/thought.rs:114-119`) richiede `theirs > mine` perché `first` sia vero: se qualcuno pressa il calciatore (3-10 m), il secondo uomo — a 15 m dal drop point ma con l'avversario "a 3 m" nella scena — **non parte**, anche se l'avversario è a 40 m dal drop point.

Il gemello esistente è cieco al difetto: `offball.rs:1038-1051` costruisce la scena a mano con `loose_rival_cm: Some(1500)` e il commento «the same rival **at the drop point**», quindi passa sempre senza passare per `decide_off_ball`. Stesso difetto nei rami SIM 192 a `offball.rs:424-430` e `:444-465`.

Con `goes_for_loose_ball(1, …)` (`behaviour.rs:95-100`), solo il rank 0 parte incondizionatamente; il secondo — la fonte delle contese — è azzerato dalla gara falsa. Risultato: un solo contendente, `technique.rs:300` non emette il `Duel`. È coerente con ADR-081:15-16 (66 incontri aerei/match, 61 vinti da un uomo solo) e con il fatto che la "C" di ADR-081 (SIM 164) abbia mosso poco la metrica. Colpisce anche il 40,8% dei duelli del motore che nascono da `Pressure` (`L0-CALIBRATION.md:239-241`): proprio i casi in cui l'avversario è vicino al pallone e la gara falsa è più sbilanciata.

### Ipotesi scartate

Slot perso/cross-tick (RUN 86: al massimo +0,43/m); `resolve_aerial` prima dell'arrivo (chiamato su posizioni small-step già raggiunte, `technique.rs:276-296`); rinvio istantaneo (`play_clearance` mette in volo, `technique.rs:488-489`); `Pending` scaduto (non ha scadenza); finestra 1 tick (SIM 205 ha esteso a tutti i small step); confronto tra unità diverse (escluso, vedi correzione sopra).

### Verdetto e correzione minima

È un **bug di percezione/lettura**, non definizione e non taratura: il giocatore confronta la propria distanza al punto che ha letto con la distanza altrui a un punto diverso. Non coinvolge `SIM_VERSION`, raggi, finestre o nuovi gate (A5-bis); non tocca `resolve_aerial` (che ha il suo guard in `lib.rs:2489-2518`) né il conteggio.

Correzione minima (non attuata): in `decide_off_ball`, calcolare `loose_rival_cm` usando **lo stesso `d` (`against`)** usato per `t.distance_cm` quando il loose ball è alto; per il ball a terra resta `ball`. Mantenere `self.perceived(id, q.id)` (gate ADR-062). `first_to_it` e `goes_for_loose_ball` restano invariati: è la scena a essere letta male. Guard minimo: stessa palla in volo, stesso drop point, stesso avversario percepito; spostare solo la posizione *attuale* della palla vicino all'avversario — prima il secondo uomo fa `Hold`, dopo `GoToBall`. Aggiungere un gemello che passi davvero per `decide_off_ball`.

---

## 5. Conclusione operativa

1. **Due bug veri e localizzati** con correzione minima e guard: il muro sulla linea di porta (Law 13, `set_pieces.rs:540`) e i due punti della gara aerea (`thought.rs:999-1004` vs `offball.rs:387-396`).
2. **Due righe non sono bug del generatore**: `offsides` ha il fischio geometricamente corretto (RUN 101) e solo due violazioni di Law 11 di portata minima; `throw_ins` ha emissione e conteggio corretti e una causa strutturale di scenario che va a DD, non a clamp.
3. Ogni cambio di comportamento richiede DD con LUNA e partita vera, `SIM_VERSION`, changelog, golden, semi e misura `ds-reference 42..101`; nessun valore va scelto guardando la banda (A5-bis).
4. Questa indagine non ha eseguito il motore né misurato l'effetto delle correzioni: le stime di impatto (+2,85 tiri in porta/match, ~20 rimesse, ≈4× duelli) sono quelle già documentate in RUN 103/20/86, non misure nuove.

Ho saltato: esecuzione di `cargo`/test e sonde quantitative (vincolo read-only), lettura integrale dei PDF di licenza e verifica empirica delle due eccezioni di Law 11. Rischio: il file `read.rs` contiene SIM 234 non committata; se viene committata, la sezione `shots_on_target` va riletta con la nuova misura, perché il forecast del blocco per potenza può muovere proprio quella riga.
