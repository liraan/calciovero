# Baseline B v1 — specifica

**Scopo:** produrre un riepilogo descrittivo della trace, non valutare la qualità del motore né guidarne il tuning.

**Input:** i dieci JSONL validati dei seed 42–51. L’input deve identificare senza ambiguità seed, `SIM_VERSION` e versione dello schema trace. File mancanti, duplicati, non validi o con versioni incompatibili devono far fallire l’esecuzione, senza produrre un report apparentemente completo.

**Misure per seed e aggregate:**
- decisioni registrate;
- opzioni presenti nei record di decisione;
- offerte e opzioni `Pass`/`Loft` eleggibili al linkage, con conteggio dei collegamenti validi quando `offered_by == target`;
- azioni lanciate e risolte, conteggiate per `action_id`;
- risoluzioni suddivise per ogni variante di `ResolutionOutcome`, incluso `Error`.

Le opzioni si contano come registrate, senza deduplicarle. Non si inferiscono collegamenti geometrici. I conteggi aggregati sono somme per seed; le percentuali aggregate, se definite, si calcolano dai totali aggregati, non dalla media delle percentuali dei seed.

**Rapporti ammessi:** copertura del linkage = opzioni eleggibili collegate / opzioni eleggibili; quota di ciascun esito = risoluzioni con quell’esito / risoluzioni totali. Omettere un rapporto se il denominatore è zero. Non introdurre rapporti decisione/lancio o altri indicatori senza una semantica documentata.

**`Error`:** valore riservato, senza emittente runtime. Atteso a zero in questa baseline. Se compare, riportarlo esplicitamente e terminare con errore: non ignorarlo né riclassificarlo.

**Output:** report leggibile e deterministico, con conteggi per seed, aggregati, denominatori usati, versioni e anomalie. Nessuna soglia di “buono/cattivo”, nessun aggiustamento del motore e nessuna conclusione causale. A parità di input, l’output deve essere identico. La generazione deve riusare la validazione della trace, senza implementare un parser più permissivo.

**Criteri di accettazione:**
1. Input conforme: report completo per tutti i seed 42–51; input mancante, duplicato o non valido: exit non-zero e nessun report parziale.
2. Per ogni `action_id`, esattamente un `launched` e un `resolved`, senza orfani o duplicati.
3. I conteggi degli esiti sommano al totale delle risoluzioni; `Error` è zero.
4. Ogni rapporto mostra numeratore e denominatore; nessun denominatore zero produce `NaN` o infinito.
5. Due esecuzioni sugli stessi input producono output identico.
6. Il digest della partita resta invariato rispetto alla modalità senza trace.
