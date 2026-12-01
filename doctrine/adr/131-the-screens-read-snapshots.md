# ADR-131 — The screens read snapshots of the core (DD-136)

- **Status:** Accepted (delegated, 2026-12-01) — the maintainer chose the separate crate ("ok al crate proprio") and, before the night of 2026-12-01, the acceptance on his behalf with the desktop and phone adapters; to be reviewed by the maintainer
- **Date:** 2026-12-01
- **Decision:** DD-136
- **Depends on:** ADR-041 (one crate per responsibility), ADR-060 (the human player's inputs), ADR-061 (one core, every screen), ADR-112 (the vault stays shut), ADR-129 (the agenda)

## Context

ADR-061 keeps the game out of the screens: the career (`ds-career`) answers, every screen reads the same season (plane B). What a screen shows, though, is still built by each screen. The agenda is the case: the desktop GUI turns `Career::agenda()` into its lines (`ds-gui-desktop`, `agenda_lines`), the phone did it again for its post (`ds-gui-android`, `post`), and the Exact prototype of 2026-12-01 (`~/cv-agenda`, outside the repo) a third time. Three copies of the same reading drift: the phone read the events by itself until 2026-12-01 (`a2388c1`). And a screen that computes its own text can say what another screen does not.

The Exact prototype showed the shape that removes the copies: a data source that answers typed snapshots and takes commands, and views that only show and ask. The same shape serves egui and Android as well as Exact, and keeps the choice of GUI reversible.

## Decision

A new crate, `ds-screens` (L1), is the one reading of the career for every screen:

1. **Snapshots.** For each screen a typed, serialisable snapshot built from `ds-career` alone: the agenda first (`AgendaScreen`: the day, the club, whether a line-up waits, whether the season is over, and its items as data — a line-up to give, a result, an injury, a ban — with the names already resolved), then the table, the squad, the board, one at a time.
2. **Commands.** The acts a screen can ask (`accept_proposal`, `continue_to_next_decision`, and later the others) are functions of `ds-screens` over `&mut Career` that return the new snapshot.
3. **Words apart.** A snapshot carries data, never a sentence; the words are in one table in `ds-screens`, in English as the whole repository is; translations come later as separate files, as the documentation's will (`README.it.md`), and the adapter reads the table for the language it shows.
4. **Adapters only.** egui, the phone and any other GUI (Exact, Slint) show snapshots and send commands; no rule of the game, no number and no sentence is computed in a screen.

No rule of the game changes, no number is added, no `SIM_VERSION` or `SEASON_VERSION` moves: what each screen shows is what it showed, read once.

## LUNA

The finger is the screen — its widgets, its language, its toolkit; the moon is what the coach knows of his club today, which is one, whichever screen shows it. Before, every screen pointed its own finger at the moon and drew it itself.

## Consequences

- Built with the agenda (`ds_screens::agenda`, the snapshot of today) and the post (`ds_screens::post`, the season's news and the open decisions, the phone's sheet), their commands `accept_proposal` and `continue_to_next_decision`, and the words in `ds_screens::words` (English). The desktop's Posta and the phone's post read them; `agenda_lines` and the phone's own reading are gone.
- `ds-screens` depends on `ds-career`; the GUIs depend on `ds-screens` (and on `ds-career` only for the career's lifetime: create, save, load).
- Twin: the same career gives the same `AgendaScreen`; the desktop and the phone list the same items from it. The desktop's `the_posta_tells_the_agenda` checks data, not strings.
- An Exact data source becomes one line a source (`"agenda" => screens.agenda().to_value()`); a change of GUI is a change of adapter, one screen at a time, reversible.
- The words of today's screens move into the English table; the Italian the desktop and the phone show today becomes, with the other translations, a separate file when the maintainer opens them.

## Rejected

- **Keeping the reading in each GUI** (today): three copies, and the phone already drifted once.
- **The snapshots inside `ds-career`:** simpler, but the career would then hold the screens' words and shapes, two responsibilities in one crate (ADR-041); the maintainer chose the separate crate.
- **Sentences in the snapshots:** a translation would then be code in the core, and a screen could not lay the same fact out its own way.
