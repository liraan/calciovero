# ADR-116 — The truth is a bundle of sources, not one provider (DD-96)

- **Status:** Accepted (delegated, 2026-11-27) — to be reviewed by the maintainer
- **Date:** 2026-11-27
- **Decision:** DD-96
- **Implements:** the maintainer's choice to keep the source of the L0 statistics open
- **Amendment (2026-11-29, DD-121):** no source is absolute truth or indispensable. Every declared source contributes only its own interval; the range is the union of the intervals and `cop` says how many sources contain the engine's value. It is a diagnostic tool, not a diktat: it imposes no choices on the player and no values on the squads, and `uncovered` invites investigating the behaviour with a real match and LUNA, not moving numbers.
- **Depends on:** ADR-008, ADR-052, `context/RULES.md` A4 and A5-bis, DD-121

## The problem

L0 compares the engine with `L0-match/reference/serie-a-2017-18.json`, a single Wyscout report. The research of 27 November 2026 shows that different sources count the same item differently (995 against 887 passes in one match; 15 contested aerial duels against 38 rows), and that no open provider alone covers all metrics with the definition the engine measures: Wyscout leaves four items non-comparable, Sofascore has 22 counts but 14 without an attributable event row. Fixing one provider in the code would force an ADR rewrite at every change and invite choosing the source by which one brings the engine closer to the band: that is A5-bis.

## Decision

The L0 reference is not a single file but a **bundle** (`bundle.json`): a data manifest declaring, for every measured metric, the real sources that describe it. (DD-121 amends the original text: there is no source "that provides it" in an absolute sense; all declared sources weigh equally as endpoints of an interval.) Several sources can coexist; an item may remain declared non-comparable with its reason, without being filled by an aggregate just to make the count.

Every source declares provenance, licence, granularity and whether its rows are attributable to a player. The filter is always **real match and LUNA**:

- **real match:** values from observed real matches, per match, with known source and licence. Team totals, model numbers or numbers chosen to bring the engine closer are not enough.
- **LUNA:** the row traces the outcome to an actor who reads the scene and chooses HOW to act. An observer's label or a team total is the finger; it can be a cross-check, not the truth about that choice.

The command `ds-reference bundle` flattens the bundle into the format `compare` already reads, validating that every metric has a source, that the source is from real matches, with `event` or `frame` granularity, attributable to an actor and with a declared licence. An `aggregate` source may be in the bundle as a cross-check, but the builder rejects it as truth. No band number is chosen from the distance to the engine.

The game's core does not read the bundle (ADR-008): only `ds-reference`, which is a tool. `SIM_VERSION` does not change, nor golden nor parameters.

## Consequences

- The original bundle contained only Wyscout 2017-18; since 2026-11-29 (DD-121) it can declare several sources per metric and the comparison uses the union of intervals with `cop`. Even with a single source the range coincides with the historical band: the decision opens the form, it does not impose numbers.
- The range and `cop` are diagnostics: they do not change the engine, impose choices on the player or fix values for the squads (which in L2 use estimates declared as `characteristics`, not L0 tuning).
- A new provider with the same schema enters as a JSON file and manifest rows: **no recompilation and no new ADR**. A new format adds a reader and a CLI branch to `ds-reference`: no L0/L1 crate.
- A new ADR is needed only if the provider changes the meaning of an existing metric, if the truth-selection rule changes, or if bands or model change.
- `compare` reads `comparable` and `note` from the reference when present, with fallback to the enum: historical files remain valid and per-source notes are no longer lost.

## Rejected

- **Replacing Wyscout with Sofascore as sole truth.** It covers 22 counts but 14 are team totals without an event row; by the LUNA filter it cannot be truth for those metrics. Choosing it because some numbers come closer is A5-bis.
- **A trait or a provider registry in code.** Today the choice is a line of data; an abstraction would only prepare a future the manifest already handles.
- **Letting `compare` choose the source by looking at the result.** The choice is in the manifest, fixed before the measure.
