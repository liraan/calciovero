# ADR-112 — The vault stays shut: the engine asks for readings, not characteristics (DD-56)

- **Status:** Accepted (delegated, 2026-11-23) — to be reviewed by the maintainer
- **Date:** 2026-11-23
- **Decision:** DD-56
- **Implements:** `context/plans/CODE-AUDIT.md` B1; ADR-003 (plane A), ADR-041 §3, ADR-063 §4
- **Depends on:** ADR-003, ADR-041, ADR-052, ADR-063, ADR-066, ADR-094

## The problem

The code audit found the vault open. `GroundTruth::latents_for` was public ("read-only access for match plugins") and returned all of a player's hidden characteristics; the engine used it (the composure of the header). `GroundTruth::characteristic(nome)` was read directly by the engine in six places: best foot and game reading in thought, the goalkeeper's explosive strength for the wall, injury predisposition for the knock. The orchestrator doc said "it never exposes a latent value"; ADR-041 §3 says the engine does not read plane A; `MatchContext.hidden` said "never read directly; only `resolve_*`". No test verified it.

## Decision

1. **Whole latents do not leave `ds-orchestrator`.** `latents_for` becomes private.
2. **The engine asks the actor for his readings, already made.** Every reading that used a characteristic becomes a method named for what the actor (or his body) knows, not for the characteristic: `strong_foot` (the foot on which he moves the ball), `believed_run_pace` (how fast he believes a mate runs, ADR-094), `choose_closed_place` (the place he closes, with his own game reading), `offside_line_misread_cm` (how much he misreads the line, OI-098), `wall_cover_cm` (how much goal the keeper covers at a free kick), `contact_force_milli` (the force of a contact on his body, ADR-066). The knock formula moves to `ds-calculator` (`duel::contact_force_milli`); the referee compares the force with the Law's threshold.
3. **A plugin reads a characteristic only through `World::characteristic` and only if its card declares it** (ADR-063 §4). Today the only one is `endurance` for fatigue.
4. **A structural test protects it**: `anti_leak::the_engine_reads_no_characteristic_but_through_its_cards` reads all the engine's source (not its tests) and fails on a `latents_for(`, on a `.characteristic(` that is not of `World`, or on a reading not declared in the card.

With LUNA: the finger is a characteristic's name in an engine file; LUNA is that what a player is, only he knows (and whoever knows him), and the world sees only what he does.

## Consequences

- No number, rule or behaviour changes: golden and seeds identical, no `SIM_VERSION`.
- Left out of this ADR and open in `CODE-AUDIT.md` (section B): the engine deciding in place of the actor (`choose_place`, the keeper's coming out, the coach's substitutions), and the orchestrator's formulas and physics that do not live in the calculator.

## Rejected

- **One method per characteristic** (`game_reading(id)`): it would be the vault open under another name.
- **Removing `World::characteristic` from the contract**: external plugins (ADR-063) must be able to read what they declare; the declaration, not the prohibition, is the rule.
