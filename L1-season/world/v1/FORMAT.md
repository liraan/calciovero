# The world pack format, version 1

The contract between the game and whoever writes packs (the importers, in another repo; whoever edits by hand). A pack is a folder with these files, in JSON (UTF-8). The validator is `ds_world::Pack::load_dir`: a pack that fails it is not loaded, and the error says the file, the entry, the field and why.

## `nation.json` (required)

| Field | Type | Rule |
| --- | --- | --- |
| `format_version` | integer | `1`; another version is rejected with its number |
| `nation` | text | not empty |
| `series` | list of `{ "name": text, "clubs": integer }` | at least one; `clubs` ≥ 2 |

## `clubs.json` (required)

A list; the sum of the `clubs` of the series is its length.

| Field | Type | Rule |
| --- | --- | --- |
| `city` | text | not empty |
| `region` | text | not empty |
| `colours` | two texts `"#RRGGBB"` (hexadecimal, as in any image editor) | the two colours are different |
| `series` | integer | the index of a series in `nation.json`; entries in series order |
| `name` | text, optional | unique among clubs; if absent, invented by the seed |
| `stadium` | text, optional | if absent, from the forms in `names/stadium_forms.json` |

## `coaches.json` (optional)

A list of hand-written coaches, each with `club` (the club number in `clubs.json`, from 0) and the fields to fix: `name`, `born` (1930-2000), `nationality`. One club per entry. What is missing is done by the seed. The coach's dispositions (his idea of the game, adaptability and the others, ADR-114) are not written here: they are hidden, like the players' characteristics.

## In `nation.json`, for each series: `bench` (optional)

How many substitutes a team can name in the squad list (the competition's rule). The coach names up to as many as the engine knows how to play (today 7); without `bench`, as many as the engine knows how to play.

## `players.json` (optional)

A list of players who override the generator.

| Field | Type | Rule |
| --- | --- | --- |
| `club` | integer | the index of a club in `clubs.json` |
| `number` | integer | the place in the squad, less than the number of roles in `names/squad_roles.json` |
| `name` | text, optional | |
| `role` | text, optional | one of the roles in `names/squad_roles.json` |
| `born` | integer, optional | year of birth, 1950-2015 |

Two entries with the same `club` and `number` are rejected.

## `names/` (required)

| File | Content |
| --- | --- |
| `word_parts.json` | `{ "start": [...], "middle": [...], "end": [...] }`: the invented words of clubs (`middle` may contain `""`) |
| `club_forms.json` | list of forms with `@` (the word) |
| `stadium_forms.json` | list of forms with `{city}` |
| `first_names.json` | list of given names |
| `surnames.json` | `{ "start": [...], "end": [...] }` |
| `squad_roles.json` | the squad, one role per place (`goalkeeper`, `full_back`, `centre_back`, `wide_midfielder`, `central_midfielder`, `striker`) |

Every list non-empty. A format change raises `format_version` and has its own entry at the bottom of this file.

## Versions

- **1** (2026-11-24): first version.
