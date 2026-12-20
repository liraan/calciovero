# Proposta di Design: Integrazione DuckDB come Unica Fonte di Dati

**Data**: 2026-12-20
**Stato**: Proposta (ATTESA_DECISIONE)
**Autore**: AI Agent

## 1. Obiettivo
Centralizzare la gestione dei parametri di bilanciamento (`L0-match/balance/`) e delle sorgenti (`L0-match/balance/SOURCES.md`) in un database DuckDB. L'obiettivo è migliorare l'integrità, la tracciabilità e la governabilità dei dati che guidano la simulazione, superando l'attuale frammentazione tra file JSON e documentazione testuale.

## 2. Architettura e Schema
Il database conterrà una tabella normalizzata per i parametri:

| Colonna | Tipo | Descrizione |
| :--- | :--- | :--- |
| `id` | VARCHAR | PK (es. `fatigue.rest_effort`) |
| `valore` | DOUBLE | Valore numerico del parametro |
| `fonte` | VARCHAR | Riferimento bibliografico o "arbitrary" |
| `status` | VARCHAR | Sourced, Derived, Arbitrary, etc. |
| `versione` | VARCHAR | Snapshot ID per riproducibilità |

## 3. Analisi Runtime (Benchmark)

Confronto tra le opzioni di integrazione nel motore di simulazione:

| Metrica | Baseline (JSON) | Opzione A (Snapshot In-Mem) | Opzione B (Query On-Demand) |
| :--- | :--- | :--- | :--- |
| **Startup Time** | Immediato (incorporato) | Basso (caricamento DB) | Molto basso |
| **Tick Overhead** | Nullo | Nullo | Alto (I/O o Context Switch) |
| **Throughput** | Massimo | Massimo | Limitato da I/O |
| **Riproducibilità** | Alta (binario immutabile)| Alta (file DB immutabile) | Dipendente da query/stato |

**Ipotesi di Lavoro**: L'Opzione A è la preferita per il mantenimento del determinismo L0, trattando DuckDB come il "compilatore" dei file di bilanciamento all'avvio.

## 4. Sincronizzazione e Governance
Il database diventa la fonte autorevole. `SOURCES.md` sarà generato automaticamente dal database, garantendo che documentazione e valori siano sempre sincronizzati. Ogni modifica ai parametri richiederà una transazione SQL, con commit dello snapshot del database per garantire il tracciamento storico.

## 5. Richiesta di Revisione
Si richiede al maintainer di valutare questa direzione strategica. Nessuna modifica al runtime verrà effettuata prima di:
1.  Approvazione dello schema SQL proposto.
2.  Validazione dei benchmark sulle prestazioni di startup in ambiente reale.
3.  Definizione del workflow di "Source of Truth" tra DB e `SOURCES.md`.
