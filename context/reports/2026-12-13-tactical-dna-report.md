# Tactical DNA e scelta del passaggio — rapporto tecnico

**Data:** 13 dicembre 2026
**Stato:** working tree, non committato (branch `oc/tactical-dna-management`)
**Scopo:** spiegare a un lettore che non conosce il repository cosa fa il sistema di
Tactical DNA, dove entra nel motore, e cosa è stato misurato.

---

## 0. Il progetto in due parole

Monorepo Rust di un simulatore di calcio a due livelli:

- **L0 (`L0-match/`)** — il motore di una singola partita. È un loop a **tick**
  (10 tick = 1 secondo simulato; `TICKS_PER_SECOND`). Ogni tick i plugin, in un
  ordine fisso, leggono lo stato del mondo e lo aggiornano: movimento, percezione,
  duelli, tecnica, portiere, arbitro, panchina, pensiero.
- **L1 (`L1-season/`)** — la stagione: calendario, line-up, giornate, classifiche.
  L1 chiama L0 una partita alla volta.

Principi che servono per capire il resto:

- **Determinismo.** Stessa partita + stesso seme ⇒ stesso risultato, bit per bit.
  Per questo esiste `SIM_VERSION`: quando cambia il comportamento del motore, sale
  la versione e si rigenerano i «golden» (hash di partite di riferimento).
- **Due piani.** *Plane A* = la verità fisica del mondo (`GroundTruth`, forze
  latenti, `SpatialState`). *Plane B* = ciò che il giocatore **percepisce**: posizioni
  viste l'ultima volta, non la verità. Un agente decide solo sulla scena percepita.
- **«Dito vs luna».** Il *dito* è la geometria (posizioni, distanze, contatori);
  la *luna* è il giocatore con identità, capacità, nervi, lettura del gioco. La
  tattica deve dare **tendenze**, non forzare il gesto: l'agency sta nel *come* il
  giocatore esegue, non nel *quale* gesto gli è concesso.
- **Salienza, non probabilità.** Le scelte sono pesi («quanto vale questa opzione»),
  mai estrazioni o cancelli che tolgono alternative (`ADR-040`).

---

## 1. Che cos'è il Tactical DNA

Un profilo tattico di squadra in stile Football Manager Team Instructions: quattro
numeri, ognuno in `[0, 1]`, con **0.0 = gioco stock** (nessuna influenza).

```rust
// L0-match/crates/ds-match-api/src/tactics.rs:26
pub struct TacticalDNA {
    pub verticality: f32,   // propensione al passaggio diretto/verticale
    pub width: f32,         // propensione ad allargare il gioco
    pub pressing: f32,      // aggressività del pressing
    pub risk_appetite: f32, // accettazione del rischio / fallo tattico
}
```

Vive in `ds-match-api` perché è un tipo condiviso da motore, API e strumenti, senza
I/O né dipendenze pesanti (vincoli del crate: nessun orologio, nessun random,
nessuna lettura da disco).

### 1.1 Come arriva al motore

| Passo | File:riga | Cosa succede |
|---|---|---|
| Configurazione | `ds-match/src/context.rs:19` | `MatchConfig { tactical_intensity, home_dna, away_dna }`; `dna_of(home)` a riga 35 |
| Costruzione stato | `ds-match/src/state.rs:952` | `MatchState::new` copia `home_dna`/`away_dna` dal config (campi a riga 280-281) |
| Ordine a partita in corso | `ds-model/src/squad.rs:195` | `Order::SetDNA(TacticalDNA)` esiste ed è riconosciuto dai canali della panchina (`bench.rs:395,484,583`: consegna a voce, timing, fattore) — **ma non è applicato**: nessun codice riassegna `home_dna`/`away_dna`. È un buco dichiarato, non un comportamento nascosto. |
| Stagione | `ds-matchday/src/lib.rs:315,351,403` | `Matchday::new` carica i profili; `run` li passa a `play` (riga 245) che costruisce il `MatchConfig` per `simulate_keyed` |

### 1.2 Da dove vengono i valori: `season_config.json`

`L1-season/crates/ds-matchday/season_config.json`:

```json
{
  "league_average_dna": { "verticality": 0.513, "width": 0.105,
                          "pressing": 0.901, "risk_appetite": 0.964 },
  "team_dna_profiles": { "Juventus": { ... }, ... }   // 20 squadre
}
```

`load_dna_profiles()` (`lib.rs:351`) legge il file **dalla CWD**; se manca o non
parsa, restituisce il DNA di default (zeri) per tutti i club, in silenzio. I club
sono indicizzati per numero (`clubs.json`); `club_dna_name()` (`lib.rs:325`) mappa
l'indice al nome del profilo, con fallback `_ => "Atalanta"` per indici ignoti.

Il file è prodotto da `tools/analyze_season_data.py`, che legge il dataset reale
`L0-match/reference/sources/openplay.json` (380 partite di Serie A 2017-18) e
`openplay_players.json`. Il mapping è **euristico**, non una regressione fittata:

- `verticality` ≈ media del carattere `risk_management` dei giocatori;
- `width` ≈ `crosses/(passes+crosses)` × 3, clampato a 1;
- `pressing` ≈ `(interceptions+tackles)/passes` × 20, clampato a 1;
- `risk_appetite` ≈ `1 − clearances/(passes+shots)`.

(Il docstring dello script a riga 8 dichiara l'obiettivo «1524 → 967 passaggi a
partita»: quella premessa è sbagliata, vedi §5.)

---

## 2. Dove entra il DNA nel pensiero del portatore

### 2.1 La catena decisionale

```
tick → plugins/thought.rs::decide
        ├─ chi ha la palla (carrier fisico, non per distanza)
        ├─ scene_from(...) → PerceivedScene      // cosa vede, Plane B
        ├─ scene.verticality / scene.width       // NUOVO: DNA del lato in possesso
        └─ Actor::decide → own_scene → build_choice → pass_candidates
                                                    └─ dna_pass_bias(...)  // NUOVO
```

`decide` (`thought.rs:36`) costruisce la scena del portatore chiamando `scene_from`
(`ds-match/src/state.rs:407`), che riempie solo fatti geometrici/percepiti. Subito
dopo (`thought.rs:188-194`):

```rust
let dna = if self.possession == Possession::Home { self.home_dna } else { self.away_dna };
scene.verticality = f64::from(dna.verticality);
scene.width       = f64::from(dna.width);
```

Quindi il DNA è **quello della squadra che ha il pallone**, non una proprietà
globale della partita: in una stessa partita le due squadre giocano il loro stile.

### 2.2 La scena percepita

`PerceivedScene` (`ds-orchestrator/src/read.rs:31`) è un pacco di fatti che il
portatore conosce: posizioni viste (non quelle vere), il proprio goal e quello da
difendere, il piede del pallone, la porta avversaria, i compagni servibili, la
mobilità dei corpi, la stima dell'errore di passaggio, l'attesa di ricezione, ecc.
Contiene **solo** cose che il giocatore può percepire o immaginare: nessun latente
nascosto (vincolo di design, ADR-019).

I due campi nuovi sono un'eccezione solo apparente: non sono un latente del
giocatore, sono **l'istruzione del mister**, che il giocatore conosce come conosce
il proprio ruolo.

### 2.3 La funzione di bias

`read.rs:1665`:

```rust
const PASS_BIAS_SCALE_CM: f64 = 3000.0;   // ~30 m: una giocata in avanti "piena"

fn dna_pass_bias(scene: &PerceivedScene, from: (i32,i32), to: (i32,i32)) -> f64 {
    // direzione d'attacco: x cresce verso il goal avversario o decresce
    let dir = if scene.goal.0 >= scene.own_goal.0 { 1.0 } else { -1.0 };

    // quanto il passaggio guadagna terreno verso la porta, -1..1
    let forward = ((to.0 - from.0) as f64 * dir / PASS_BIAS_SCALE_CM).clamp(-1.0, 1.0);

    // quanto il bersaglio è largo: |y| / mezza larghezza del campo, 0..1
    // (le porte stanno a metà larghezza: goal.1 è la mezza larghezza, y=0 è il centro)
    let lat = (to.1.abs() as f64 / scene.goal.1 as f64).clamp(0.0, 1.0);

    let v = 1.0 + scene.verticality.clamp(0.0,1.0) * forward;  // 0..2
    let w = 1.0 + scene.width.clamp(0.0,1.0) * lat;            // 1..2
    (v * w).clamp(0.25, 2.0)
}
```

Proprietà da notare:

- Con DNA a zero il fattore è **esattamente 1.0**: il gioco stock è bit-identico.
- Il fattore resta in `[0.25, 2.0]`: al massimo quadruplica il rapporto tra
  l'opzione migliore e la peggiore, **ma nessuna opzione sparisce**. È un bias di
  salienza, non un cancello (LUNA: il giocatore può ancora servire indietro o in
  mezzo se la scena lo chiede).
- `verticality` agisce sul **guadagno territoriale verso la porta** (non su
  «passaggio corto/lungo»: un lancio all'indietro di 30 m viene penalizzato, un
  appoggio in avanti di 10 m premiato un terzo).
- `width` agisce sulla **lateralità del bersaglio**, indipendente dalla squadra:
  `y = 0` è il centro, `|y|/goal.1 = 1` è la linea laterale.

### 2.4 Dove viene applicato

`pass_candidates` (`read.rs:1690`) costruisce un candidato per ogni compagno:

- **passaggio a terra** (`ChoiceKind::Pass`): il valore `gain` — spazio raggiunto ×
  qualità della linea × libertà del ricevitore — viene moltiplicato per
  `dna_pass_bias(scene, pos, gain_at)` (riga 1811), cioè valutato **dove il pallone
  arriva** (il punto d'incontro previsto), non dove il compagno sta fermo;
- **pallone alto** (`ChoiceKind::Loft`): stesso bias sul punto di atterraggio
  `tpos` (riga 2004), insieme a linea, spazio e stanza d'atterraggio.

Il `gain` così corretto entra in `worth_of(...)` insieme a `risk_appetite`,
all'errore atteso e alla perdita in caso di passaggio sbagliato: il DNA non
sostituisce la valutazione del rischio, la modula.

Rete di sicurezza: i candidati restano tutti nella lista; il bias cambia solo
quanto «brillano» nella scelta finale di `GroundTruth::resolve_choice`.

### 2.5 L'altro canale già collegato: pressing

Prima di questo lavoro l'unico campo del DNA letto dal motore era `pressing`,
in `offball.rs:330`:

```rust
let press = th.carrier * in_time(c.distance_cm) * c.left * (1.0 + s.pressing_bias);
```

`pressing_bias` moltiplica la salienza del pressing off-ball di ogni giocatore del
lato (con i valori calibrati ~0.9, quasi raddoppia). Non è un cancello: un giocatore
può ancora scegliere di non uscire.

`risk_appetite` resta **inerte** (nessuna lettura nel motore). `tactical_intensity`
è uno stub: memorizzato in `MatchState` con `#[allow(dead_code)]`, e
`PressureBalance::dynamic_threshold` (che lo userebbe) non è chiamato da nessuno.

---

## 3. Come si misura

Il KPI contestato è «passaggi a partita». Tre strumenti, uno giusto:

| Strumento | Cosa misura davvero | Verdetto |
|---|---|---|
| `ds-standings --example season_realism` | solo punti/gol/risultati di una stagione intera | inutile per i passaggi, e lentissimo (~28 s/partita) |
| probe di `ds-reference` (`scene.rs`) | **cambio di carrier** tra compagni = «passaggio completato» | **sbagliato**: conta deviazioni, rilanci raccolti, parate recuperate (l'audit `research_notes/Fonti statistiche Serie A aggiornate/audit_bug_repo.md`, riga 10, lo classifica come bug di misura) |
| `ds-match/examples/pass_probe.rs` | eventi `EventType::Pass` emessi davvero da `fact.rs::classify` | **giusto** |

### 3.1 Il probe

```bash
cargo run --release -p ds-match --example pass_probe -- 3
```

Fa `N` partite per profilo dai semi `42, 43, …` (fixture deterministiche
`ds_fixtures::match_fixture` + `simulate_from_seed`), e per profilo conta gli eventi
`Pass`, `Shot` e i gol. Ogni riga è una media per partita. Circa 10–20 s a partita
in release: `N=3` in 2–3 minuti.

Profili: stock (DNA 0), max vertical (`v=1`), max wide (`w=1`), vertical+wide,
media lega calibrata (`v=0.513, w=0.105, pressing=0.901, risk=0.964`), tutti con lo
stesso DNA per casa e ospiti.

### 3.2 Risultati (semi 42–44)

| profilo | pass/match | tiri | gol |
|---|---|---|---|
| stock (DNA 0) | **961,3** | 74 | 8 |
| max vertical | 847,0 | 92 | 4 |
| max wide | 1460,7 | 37 | 3 |
| vertical+wide | 1314,0 | 63 | 5 |
| media lega calibrata | 1046,3 | 82 | 3 |

Su due semi (42–43) lo stock dava 984,0 e il verticale massimo 834,5: il segno
dell'effetto è stabile, il valore assoluto ha il rumore di poche partite.

Lettura:

- **il collegamento funziona**: `verticality` abbassa i passaggi (−12% al massimo),
  `width` li alza (+52% al massimo), insieme si compensano;
- la **media calibrata va nella direzione sbagliata** (+8,8%), perché `pressing`
  (già collegato prima, 0,90 quasi raddoppia la salienza del pressing) pesa più di
  `verticality`, e `width` calibrata è quasi zero (0,105).

---

## 4. Il dato che cambia la premessa

Il target reale della Serie A 2017-18 è **966,868 passaggi a partita** (media sul
dataset `openplay.json`). Si credeva che il motore ne producesse ~1524. La misura
vera degli eventi `Pass` dice **961,3** (e 984 su due semi): lo stock è già a
target, entro l'1%.

Il 1524 era un **artefatto del probe di `ds-reference`**, non un difetto del
motore: quel probe contava ogni cambio di carrier come passaggio completato, quindi
includeva deviazioni, palloni raccolti dopo un rilancio e parate recuperate. La
conclusione operativa: **non c'è un divario di volume di passaggi da chiudere**, e
i pesi del calibratore non vanno usati come target di realismo finché non vengono
ri-derivati su una misura corretta.

---

## 5. Garanzie e verifiche

- **Backward compatibility**: `MatchConfig::default()` ha DNA a zero; il fattore di
  bias vale 1.0 esatto; i golden L0 restano identici (224 test lib + 94 test di
  suite di `ds-match`, 4 ignored, tutti verdi).
- **Guard dedicato**: `read.rs:3600`
  `the_tactical_dna_nudges_a_pass_and_zero_is_stock` verifica che (a) DNA 0 dia
  fattore 1.0, (b) `verticality=1` alzi la salienza dell'avanti e abbassi quella
  dell'indietro, (c) `width=1` alzi la salienza del passaggio in fascia.
- **Altri test**: `ds-orchestrator` 134+3, `ds-match-api` 3, `ds-matchday` 1, verdi.
- **Qualità**: `cargo clippy -D warnings` e `cargo fmt --check` puliti sui quattro
  crate toccati (è stato chiuso anche il debito clippy preesistente del work DNA:
  `mul_add`, cast, `Eq` su `SpatialState`, import inutilizzati, `match_same_arms`).
- **Nessun bump**: `SIM_VERSION`, changelog e golden non sono stati toccati, perché
  con DNA a zero il comportamento è identico. Se in futuro un DNA non-zero diventa
  il default, servono bump e rigenerazione.

---

## 6. Limiti noti e lavoro aperto

1. `risk_appetite` non è letto da nessuna parte del motore: campo morto.
2. `Order::SetDNA` è riconosciuto dai canali della panchina ma **non applicato**:
   non aggiorna il DNA a partita in corso.
3. `tactical_intensity` è uno stub (`allow(dead_code)`); `dynamic_threshold` non è
   mai chiamato.
4. Il calibratore è euristico e ha la premessa sbagliata (~1524): va rifatto sulla
   misura corretta (probe) se si vuole che i profili «suonino» come le squadre reali.
5. `load_dna_profiles` legge `season_config.json` dalla CWD e, se non lo trova,
   ripiega in silenzio sul DNA zero: un avvio da una directory diversa spegne la
   calibrazione senza errori. `club_dna_name` ha fallback `_ => "Atalanta"` per
   indici fuori tabella — silenzioso anche questo.
6. `tools/ds-demo` non compila per un errore `E0277` preesistente e non collegato
   (`Order`/`Instruction` non sono `Eq` ma `friendly.rs` li deriva).

---

## 7. Mappa dei file

| File | Ruolo |
|---|---|
| `L0-match/crates/ds-match-api/src/tactics.rs:26` | definizione `TacticalDNA` (4 `f32`), `TacticalIntensity` |
| `L0-match/crates/ds-match/src/context.rs:19` | `MatchConfig` con `home_dna`/`away_dna`, `dna_of` |
| `L0-match/crates/ds-match/src/state.rs:280,952` | DNA nello stato di partita |
| `L0-match/crates/ds-match/src/plugins/thought.rs:188` | scelta del DNA del lato in possesso, riempimento scena |
| `L0-match/crates/ds-orchestrator/src/read.rs:31,122-129,1665,1690,1811,2004` | campi scena, costante scala, bias, applicazione a terra e alto |
| `L0-match/crates/ds-orchestrator/src/offball.rs:330` | `pressing_bias` (già collegato prima) |
| `L0-match/crates/ds-match/src/plugins/bench.rs:395` | canali degli ordini, `SetDNA` riconosciuto ma non applicato |
| `L0-match/crates/ds-match/examples/pass_probe.rs` | misuratore `Pass`/tiri/gol per profilo |
| `L1-season/crates/ds-matchday/src/lib.rs:245,315,351,403` | caricamento profili, `play`, passaggio a `simulate_keyed` |
| `L1-season/crates/ds-matchday/season_config.json` | media lega + 20 profili |
| `tools/analyze_season_data.py:8,54` | calibratore openplay → DNA (premessa da correggere) |
| `L0-match/reference/sources/openplay.json` | dataset reale 2017-18 (380 partite, target 966,868 pass/match) |

---

## 8. Glossario minimo

- **tick** — passo di simulazione, 1/10 di secondo.
- **golden** — partita di riferimento registrata come hash; se il motore cambia,
  l'hash cambia e il test fallisce.
- **`SIM_VERSION`** — numero di versione del comportamento del motore.
- **Plane A / Plane B** — verità fisica del mondo / ciò che il giocatore percepisce.
- **salienza** — peso relativo di un'opzione nella scelta; mai una probabilità.
- **gain** — valore stimato di una giocata (spazio raggiunto, linea, libertà).
- **ADR / DD / SIM** — registri decisionali del progetto (decisioni architetturali,
  design decisions, versioni del motore).
