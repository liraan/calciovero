# Proposta di Design: Integrazione DuckDB come Unica Fonte di Dati

**Data**: 2026-12-20
**Stato**: Proposta (ATTESA_DECISIONE)
**Autore**: AI Agent

## 1. Obiettivo
Centralizzare la gestione dei parametri di bilanciamento (`L0-match/balance/`) e delle sorgenti (`L0-match/balance/SOURCES.md`) in un database DuckDB. L'obiettivo è migliorare l'integrità, la tracciabilità e la governabilità dei dati che guidano la simulazione, superando l'attuale frammentazione tra file JSON e documentazione testuale.

## 2. Architettura e Schema
Il database conterrà tabelle per i parametri, con gestione esplicita delle strutture nidificate (es. `FatigueBalance`, `MovementBalanceRaw`).
*   **Mappatura**: Le strutture nidificate verranno normalizzate in tabelle collegate o gestite tramite colonne di tipo `JSON` supportate da DuckDB.
*   **Type Safety**: Il caricamento in Rust avverrà tramite mapping `DB -> Struct` (es. macro `serde` o `sqlx`), garantendo la type safety tra lo schema DB e il runtime.

| Colonna | Tipo | Descrizione |
| :--- | :--- | :--- |
| `id` | VARCHAR | PK (es. `fatigue.rest_effort`) |
| `valore` | DOUBLE/JSON | Valore numerico o struct serializzata |
| `fonte` | VARCHAR | Riferimento bibliografico o "arbitrary" |
| `status` | VARCHAR | Sourced, Derived, Arbitrary, etc. |
| `versione` | VARCHAR | Snapshot ID per riproducibilità |

## 3. Analisi Runtime (Benchmark)
Confronto tra le opzioni di integrazione nel motore di simulazione:

| Metrica | Baseline (JSON) | Opzione A (Snapshot In-Mem) | Opzione B (Query On-Demand) |
| :--- | :--- | :--- | :--- |
| **Startup Time** | Immediato (incorporato) | Basso (caricamento DB) | Molto basso |
| **Tick Overhead** | Nullo | Nullo | Alto (I/O, parsing, marshalling) |
| **Throughput** | Massimo | Massimo | Limitato da I/O e marshalling |
| **Riproducibilità** | Alta (binario immutabile)| Alta (file DB immutabile) | Dipendente da query/stato |

**Ipotesi di Lavoro**: L'Opzione A è la preferita per il mantenimento del determinismo L0, trattando DuckDB come il "compilatore" dei file di bilanciamento all'avvio.

### 3.1 Requisiti Benchmark Dettagliati
L'Opzione B dovrà misurare esplicitamente il costo del *parsing* e del *marshalling* (DB → struct Rust) a ogni tick per garantire che non introduca regressioni inaccettabili rispetto alla baseline `serde_json`.

## 4. Sincronizzazione e Governance
Il database diventa la fonte autorevole. `SOURCES.md` sarà generato automaticamente dal database.

### 4.1 Impatto Dipendenze (Cargo.toml)
L'integrazione richiederà l'aggiunta della dipendenza al crate `duckdb` in `Cargo.toml`. La supply chain sarà valutata per minimizzare l'impatto sul tempo di compilazione e sulla dimensione del binario.

## 5. Design Dettagliato Futuro (Lavoro di Implementazione)
Prima di qualsiasi implementazione verranno definiti:
*   **Versionamento Schema**: Gestione migrazioni SQL e versionamento del dataset.
*   **Immutabilità**: Uso di snapshot del database versionati per garantire che ogni simulazione utilizzi lo stesso set di parametri.
*   **Rollback**: Procedura documentata per il ripristino immediato da commit Git precedente in caso di corruzione o errore di schema.

## 6. Richiesta di Revisione
Si richiede al maintainer di valutare questa direzione strategica. Nessuna modifica al runtime verrà effettuata prima di:
1. Approvazione dello schema SQL proposto e della mappatura delle strutture nidificate.
2. Validazione dei benchmark sulle prestazioni (Startup, Tick Overhead, Throughput, Riproducibilità).
3. Definizione del workflow di "Source of Truth" tra DB e `SOURCES.md`.
