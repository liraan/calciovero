# Fonti per le quattro righe fuori banda — verifica 28 novembre 2026

Ambito: ricerca **read-only**, richiesta dal maintainer per le righe di SIM 233 (`L0-CALIBRATION.md`, "La misura del 233"): `offsides` 6,77 contro 4,26 ± 2,40, `shots_on_target` 13,18 contro 8,69 ± 3,22, `throw_ins` 22,10 contro 42,72 ± 8,92, `aerial_duels` 9,53 contro 38,14 ± 12,98. Nessun file del motore, nessun `SIM_VERSION`, nessuna banda o soglia scelta guardando la metrica (A5-bis). Le origini dei numeri e le cause già archiviate sono in `context/plans/L0-CALIBRATION.md` (RUN 86, 87, 96, 101, 103) e in `context/STATE.md`.

Etichette: **[VERIFICATO]** = letto direttamente nella fonte il 28/11/2026; **[DEDUZIONE]** = inferenza mia. Il `websearch` interno ha risposto HTTP 402: le ricerche sono state fatte con DuckDuckGo Lite e le pagine verificate con fetch diretto.

## Takeaway

- **[VERIFICATO]** La domanda aperta non è "quanti eventi fa il calcio vero", ma *come* nascono quegli eventi. I totali di squadra di Sofascore/Statof/StatCaddie sono solo un controllo di freschezza delle bande: `bundle.json` li rifiuta come verità.
- **[VERIFICATO]** Le fonti che possono rispondere al *come* sono event-level con posizioni: StatsBomb Open Data + 360 (frame dei passaggi, outcome `Pass Offside`, eventi `Goal Keeper`, duelli aerei), IDSSE/Bassek 2025 (eventi + TRACAB, CC BY 4.0) e SkillCorner Open Data (tracking broadcast, 10 partite).
- **[VERIFICATO]** Le quattro righe **non** si chiudono con questa ricerca: due hanno una definizione che spiega il divario (aerei, tiri in porta), due hanno ancora bisogno di una misura su dati reali (ritiro della linea negli offside, retropassaggi presi con le mani).
- **[VERIFICATO]** `sosserstats.com` non esiste (DNS `ENOTFOUND`); `soccerstats.com` risponde 403 Cloudflare da questo ambiente e indicizza risultati/forma/gol, non eventi con definizioni per queste quattro metriche. Non è utilizzabile come fonte qui.

## 1. `offsides` 6,77 — banda 4,26 ± 2,40

- **[VERIFICATO]** [Wyscout Offside](https://dataglossary.wyscout.com/offside/) (eventId 6, subEventId 60): conta solo gli offside fischiati dall'arbitro con calcio libero indiretto alla squadra avversaria; le azioni fra il pass all'uomo in fuorigioco e la decisione sono ignorate, e così quelle annullate da VAR. È la stessa unità del motore (`FreeKick` con `reason: offside`), non una definizione diversa.
- **[VERIFICATO]** [StatCaddie, Serie A 2026/27](https://statcaddie.co.uk/leagues/serie-a/stats/offsides): 2,1 offside per squadra e **4,1 per partita** su 12 giornate. La banda 2017-18 è ancora fresca; il valore del motore non è spiegato da un cambio di frequenza reale.
- **[VERIFICATO]** [IFAB Law 11](https://www.theifab.com/laws/latest/offside/): la posizione si giudica al momento in cui il pallone è giocato o toccato dal compagno.
- **[VERIFICATO]** StatsBomb Open Data etichetta il passaggio come `pass.outcome.name = "Pass Offside"`. In una partita con 360 (id `3764440`) ho contato 1.150 passaggi con frame: quindi il frame esiste **al passaggio**. Se ne esiste uno anche 3 secondi prima, si può misurare direttamente il ritiro della linea del penultimo difensore.
- **[DEDUZIONE]** È il test che risponde al RUN 101: il 73% dei flag del motore nasce perché la linea arretra fra due decisioni dell'attaccante. Con LUNA il dito è il fischio e la linea, la luna è il difensore che sceglie di arretrare e l'attaccante che sceglie quando passare: la fonte misura il dito (posizioni), la scelta resta nel motore. Nessun margine di 50 cm va cambiato guardando il conteggio.
- **Gap**: non ho trovato una fonte pubblicata che dia la frequenza del ritiro della linea tra due decisioni. Resta una misura da fare, non una taratura.

## 2. `shots_on_target` 13,18 — banda 8,69 ± 3,22

- **[VERIFICATO]** [Wyscout Shot](https://dataglossary.wyscout.com/shot/) (eventId 10, subEventId 100): i blocchi sono tiri ma non sono "riusciti"; i tiri che colpiscono il legno non sono in porta; rigori e calci liberi diretti sono tiri. [Sportmonks](https://www.sportmonks.com/glossary/shots-on-target/) esclude esplicitamente i blocchi. La catena del RUN 103 (19,12 tiri in porta grezzi − 5,72 blocchi = 13,40) è quindi coerente con le definizioni: **il conteggio non è in difetto**.
- **[VERIFICATO]** [IFAB Law 12](https://www.theifab.com/laws/latest/fouls-and-misconduct/): il portiere che prende con le mani un passaggio deliberato di un compagno commette infrazione e si gioca con calcio libero indiretto dal punto del contatto (Law 10 per il gol del battitore).
- **[VERIFICATO]** StatsBomb Open Data ha eventi `Goal Keeper` con outcome `Collected`, `Claim`, `Clear`, ecc. e passaggi con destinatario: l'infrazione è rilevabile per inferenza, ma **non ha un'etichetta "deliberato/backpass"**. Sonda di fattibilità (§3): 0,88 portate con le mani dopo pass di un compagno a partita in 8 partite, numero che include anche prese non infrazionali e quindi non è una banda.
- **[VERIFICATO]** [López García et al., 2018](https://diposit.ub.edu/items/4140eb37-b319-47d2-89d0-17e4becdf05d): 447 calci liberi indiretti in 64 partite del Mondiale 2010 (6,98/match), ma *tutte le cause*; è un limite superiore, non la frequenza del retropassaggio.
- **Gap**: nessuna fonte verificata isola la frequenza del pass deliberato al portiere preso con le mani. La riga resta fuori con la causa dichiarata di RUN 103; l'extra nasce dai 3,83 calci indiretti/m del SIM 229, non da un errore di misura.

## 3. Sonda di fattibilità su StatsBomb open data (non una misura di banda)

**[VERIFICATO]** Otto partite con 360 del repository [StatsBomb/open-data](https://github.com/statsbomb/open-data), id `3773457`, `3773466`, `3773474`, `3773477`, `3773497`, `3773523`, `3773526`, `3773547`. Sono **otto partite del Barcellona nella Liga 2020/21**: campione volutamente piccolo e sbilanciato, usato solo per vedere se i campi esistono, non per confrontarsi con le bande Wyscout.

| Conteggio grezzo | Totale su 8 | Media/partita |
|---|---:|---:|
| Tiri | 214 | 26,75 |
| Duelli con etichetta aerea | 169 | 21,13 |
| Pass con `outcome = Pass Offside` | 24 | 3,00 |
| Pass con `type = Throw-in` | 248 | 31,00 |
| Portiere che gioca con le mani dopo pass di un compagno | 7 | 0,88 |

Antecedenti dell'evento precedente il `Throw-in` (248 casi): ricezione 50, blocco 45, passaggio 34, duello 33, spazzata 28, errore di controllo 19, il resto minore. **[DEDUZIONE]** Il grezzo StatsBomb permette quindi di ricostruire *cosa* ha mandato la palla fuori, almeno come evento precedente; non dà la causa fisica (chi ha toccato per ultimo e dove), che è il gap del DD-94. I numeri della tabella non vanno usati come verità né per tarare.

## 4. `throw_ins` 22,10 — banda 42,72 ± 8,92

- **[VERIFICATO]** [Wyscout Throw in](https://dataglossary.wyscout.com/throw_in/) (eventId 3, subEventId 36): sempre dopo un `Ball out`, non conteggiato come passaggio; se l'arbitro fa ripetere il lancio, viene taggata solo l'ultima esecuzione.
- **[VERIFICATO — errore nella documentazione]** La pagina [Wyscout Ball out](https://dataglossary.wyscout.com/ball_out/) scrive che oltre la *touchline* si darebbero calcio di porta o d'angolo e oltre la *byline* una rimessa: è invertito rispetto alla Regola 9. Non va usata come fonte per la direzione d'uscita; il dump grezzo, non il glossary, resta l'autorità.
- **[VERIFICATO]** [Stone, Kubayi, Smith & North, 2025, open access](https://shura.shu.ac.uk/35132/): 1.826 partite di cinque leghe 2022/23, 71.220 fasi da rimessa (StatsBomb), **39 rimesse/partita**. Il lancio all'indietro ha successo di primo contatto nel 99,5% dei casi, laterale 96,9%, in avanti 71,3%; il riavvio entro 0-5 s riesce nel 94,4% contro 78,31% oltre 15 s. Risponde al *come* si lancia (DD-99), non a cosa manda il pallone fuori.
- **[VERIFICATO]** [Statof Serie A](https://statof.com/stats/serie-a/throw-ins) 18,6 rimesse per squadra (~37,2/partita, ultime 20); [Sofascore JUV–VEN](https://www.sofascore.com/api/v1/event/16285091/statistics) 19+26 = 45. Volumi correnti coerenti con la banda, ma totali di squadra senza definizione pubblicata.
- **Gap**: nessuna fonte pubblicata dà la distribuzione delle cause che mandano il pallone fuori (DD-94 chiuso in RUN 87 come emissione completa, senza gesto "fuori" nel dump). La sonda §3 mostra che la domanda è misurabile su event-level; non la chiude.

## 5. `aerial_duels` 9,53 — banda 38,14 ± 12,98

- **[VERIFICATO]** [Wyscout Aerial duel](https://dataglossary.wyscout.com/aerial_duel/) (eventId 1, subEventId 10): con più di due giocatori avversari che competono nello stesso momento, **viene registrato un duello per ogni contendente**; vince chi tocca per primo (tag 703), anche con fallo subito. È la spiegazione diretta del divario tra 38,14 (Wyscout, righe per giocatore), 15 contest (Sofascore) e 27,2 (Statof): non sono la stessa unità.
- **[VERIFICATO]** [SoccerAnalytics, Mondiale 2022 da StatsBomb open data](https://socceranalytics.net/articles/aerial-duels-and-heading-data.html) e [dati pubblicati](https://socceranalytics.net/data/stats/aerial-duels-and-heading-data.json): 2.204 duelli in 64 partite, **34,4/partita**; il duello è una coppia vittoria+sconfitta collegata al tocco del vincitore; 353 duelli (16,0%) da rinvio dal fondo, 487 (22,1%) da rimessa, 26,9% da angoli/punizioni; il 42,5% dei secondi ball è riconquistato dall'avversario. Limite dichiarato dalla fonte: non registra quota né grado di contesa del salto.
- **[VERIFICATO]** [Statof Serie A](https://statof.com/stats/serie-a/aerials) 13,6 aerials per squadra (~27,2/partita); Sofascore 15 contest in JUV–VEN. Ancora una volta, il numero dipende dalla definizione.
- **[VERIFICATO]** Il RUN 96 misura che il motore contesta **0%** dei rinvii dal fondo e che il 40,8% dei suoi duelli nasce da pressione, categoria assente nel referto. La fonte qui sopra dice che nel calcio vero i rinvii sono il 16% dei duelli e le rimesse il 22%: è evidenza per la DD dottrinale, non autorizzazione a cambiare ADR-081 o a scegliere raggi.

## 6. Triage delle fonti proposte nel panorama generale

| Fonte | Verdetto | Base verificata |
|---|---|---|
| StatsBomb Open Data + 360 | da usare per il *come*, con attribuzione e logo | [README](https://raw.githubusercontent.com/hudl/open-data/master/README.md); esiste `LICENSE.pdf`. Il testo integrale è già trascritto in `licenze_e_costi.md` §1: uso research-only, divieto di sfruttamento commerciale anche delle analisi derivate. |
| Wyscout / Pappalardo (Scientific Data 2019) | già in casa; nessun guadagno | [paper](https://www.nature.com/articles/s41597-019-0247-7): CC BY 4.0, 7 competizioni 2017/18, 1.941 partite, 3.251.294 eventi. |
| IDSSE / Bassek 2025 (Scientific Data) | utile, campione piccolo | [repo](https://github.com/spoho-datascience/idsse-data): 7 partite Bundesliga, eventi + posizioni TRACAB, CC BY 4.0 con obbligo di citare DFL e il paper. |
| SkillCorner Open Data | utile ma limitato | [repo](https://github.com/SkillCorner/opendata): 10 partite A-League 2024/25 con tracking e Dynamic Events; `LICENSE` MIT per il codice, README chiede credito per i dati senza licenza dati esplicita. |
| Impect Open Data | da leggere prima | [repo](https://github.com/ImpectAPI/open-data): Bundesliga 2023/24 con packing/xG; README rimanda a `LICENSE.pdf` con termini propri, non CC BY. |
| football-data.co.uk | scartato come base | [Contact](https://football-data.co.uk/contact.php): uso per privati, betting personale o ricerca accademica; « NOT intended for commerical or AI data training projects ». Copre 7 metriche su 22. |
| Sofascore / StatCaddie / Statof | solo controllo di freschezza | totali di squadra, nessun glossario completo; i ToS di Sofascore vietano scraping/riutilizzo senza consenso (`browser_metriche.md` Q3). |
| `socceraction` / `kloppy` | non entrano | librerie Python di normalizzazione, non fonti; il progetto è Rust con ADR-041/112. |

Le clausole complete e il confronto commerciale sono già in `licenze_e_costi.md`: qui non le duplico, segnalo solo il diverso esito della verifica di oggi.

## 7. Come procedere (decisione operativa, nessun file del motore)

1. Misurare su un campione dichiarato di partite StatsBomb con 360, per ogni `Pass Offside`, la linea del penultimo difensore al passaggio e 3 secondi prima: è il test del RUN 101 sul ritiro difensivo.
2. Verificare se il retropassaggio preso con le mani è isolabile dagli eventi `Goal Keeper` + passaggio; se non lo è, la riga resta aperta con la causa dichiarata.
3. Usare le fonti di definizione (Wyscout glossary, Stone 2025, SoccerAnalytics) per le voci DD già archiviate, senza trasformare i loro numeri in tarature.
4. Non aprire nuove DD, non bumpare `SIM_VERSION`, non rigenerare golden o semi finché una fonte non risponde a una domanda concreta.

## 8. Verdetto: le fonti chiudono le righe? (verifica 28/11/2026)

Distinzione necessaria. «Chiudere» può voler dire **(A)** portare la metrica in banda, o **(B)** archiviare la causa come differenza dichiarata/bug corretto secondo `CLAUDE.md`. Per (A) la risposta è **no per tutte e quattro**: nessuna fonte autorizza un numero, una soglia, un gesto o un `SIM_VERSION` nuovo (A5-bis), e la scelta del maintainer resta «cercare fonti», non tarare (`STATE.md`, 28/11). Per (B) il verdetto è parziale:

| Riga | Chiude la causa? | Cosa manca ancora |
|---|---|---|
| `offsides` 6,77 | **No** | Wyscout dice *cosa* è conteggiato (solo fischi con IFK), non quante volte la linea arretra fra due decisioni. StatsBomb 360 ha il frame **al pass** in 4/4 offside della partita provata, ma non è tracking continuo: il frame precedente più vicino è a 0,56 s, 0,93 s, 0,96 s e **47,35 s**. La misura del RUN 101 è fattibile solo quando c'è un frame vicino; serve un campione con frame più densi o tracking continuo (IDSSE: 7 partite; SkillCorner: 10). |
| `shots_on_target` 13,18 | **Parzialmente** | Chiude la domanda di conteggio (Wyscout/Sportmonks escludono i blocchi, come fa il motore — già stabilito in RUN 103). Non chiude la domanda aperta: nessuna fonte dà la frequenza del pass deliberato al portiere preso con le mani. IFAB dà la regola, StatsBomb dà gli eventi ma non l'etichetta «deliberato», l'articolo sugli IFK dà tutte le cause insieme. |
| `throw_ins` 22,10 | **No** | Stone 2025 dà volume (39/partita) e tecnica di lancio, Statof/Sofascore danno il totale corrente: nessuno dà la distribuzione delle azioni che mandano il pallone fuori. Il DD-94 aspetta una fonte che registri **l'uscita**: il vocabolario StatsBomb non ha un evento `Ball Out` (verificato in `event-types.md`), quindi la sonda dell'evento precedente è un'inferenza, non l'uscita registrata. |
| `aerial_duels` 9,53 | **Sì, solo per l'unità** | Il glossary Wyscout dice esplicitamente che con più contendenti si registra un duello **per ogni giocatore**: è la fonte che mancava per dichiarare l'unità non confrontabile (DD-93, già chiuso in RUN 91). Le origini StatsBomb (16% rinvii, 22% rimesse) spiegano perché il motore, che non contesta i rinvii, resta basso. **Correzione (28/11, seconda verifica):** 38,14 è **già** il numero di contese per partita, non di righe: `serie-a-2017-18.json:5-8` dice esplicitamente «Wyscout records a duel once for each player; the count is halved to give one per contest» e `L0-CALIBRATION.md:892-894` riproduce 28.985 record ÷ 380 partite = 76,28 righe, dimezzate a 38,138. La frase scritta qui in precedenza («38,14 righe ÷ ~2 ≈ 19 contese») era un doppio dimezzamento: **sbagliata**. Il divario vero è 9,53 contro ~38 contese (≈4×), e `engine.rs:74-76` conta già 1 `Duel{aerial:true}` per contesa, la stessa unità della banda. StatsBomb 34,4/partita in un'altra competizione è solo un controllo di ordine di grandezza. |

**Conclusione operativa:** le fonti non chiudono L0; trasformano tre domande cieche in misure fattibili e chiudono definitivamente la sola domanda di definizione dei duelli aerei. Il passo successivo resta una sonda read-only (frame 360 sugli offside, antecedenti delle rimesse, associazione righe/contese), non un cambio di modello. Nessun valore di quelle tabelle va usato per tarare.

Ho saltato: lettura integrale di `LICENSE.pdf` StatsBomb/Impect in questa sessione (già trascritta il 27/11 per StatsBomb), ispezione delle UI degli aggregatori e misure sul motore. Rischio: i PDF possono porre condizioni di riuso più strette del README; verificarli prima di incorporare dati nel repository.
