# The player model in Calcio Vero — state of the code (27/11/2026)

Report by the explorer agent, cleaned up and kept here. It read only code and tests; it did not modify the repository.

## 0. Summary

Today a player is not a single object:

1. **Plane B, visible**: `ds_model::Player` contains identity, name, role as a label, body (height/weight) and physical/psychological states. It contains no latent (`L0-match/crates/ds-model/src/player.rs:5-11`, `:173-192`).
2. **Plane A, hidden**: `PlayerLatents` lives in `ds-db`, is not serializable, has no `Debug`, is derived by key and read only by the orchestrator (`L0-match/crates/ds-db/src/latents.rs:1-20`, `:39-50`; `ds-db/src/lib.rs:9-15`).

The "real" player in the current code is the pair: `Player` with a stable `PlayerId` + body + states, and `PlayerLatents` derived from `(world_seed, PlayerId, characteristic)`, possibly shaped by the role profile. In L1 an identity key is added linking the place on the pitch to the real player for the whole season.

There is no door today for entering a real person's values one by one: you can change a role's common profile in `profiles.json`, but not override the individual footballer.

## 1. What exists in the code

### 1.1 The visible entity: `Player`

`ds-model/src/player.rs:173-192`:

| Field | Type | Meaning |
|---|---|---|
| `id` | `PlayerId` | generational identity `(slot, generation)` (`ds-core/src/ids.rs:30-32`) |
| `name` | `String` | display label only |
| `role` | `RoleId` | non-empty string; at L0 it is a label (`player.rs:46-72`) |
| `height_cm` | `u16` | visible biographical datum, used by formulas |
| `weight_kg` | `u16` | visible biographical datum, used by formulas |
| `physical` | `PhysicalStateMinimal` | physical state |
| `psychological` | `PsychologicalStateMinimal` | mental state |

`Player::try_new` validates non-empty name, non-zero height and weight (`:194-236`).

Physical state (`:75-116`): `condition`, `match_sharpness`, `fatigue`, `cognitive_fatigue`, `damage`, all 0..1.
Psychological state (`:131-160`): `confidence`, `morale`, `pressure_load`, all 0..1.

### 1.2 The hidden latents: `PlayerLatents`

`ds-db/src/latents.rs:39-50` defines four families, 30 `f32` fields:

| Family | Fields | Line |
|---|---|---|
| `PhysicalLatents` (8) | `explosive_force`, `max_speed`, `injury_proneness`, `reactivity`, `maximal_force`, `body_control`, `endurance`, `joint_mobility` | `:52-80` |
| `TechnicalLatents` (9) | `finishing`, `passing`, `first_touch`, `tackling`, `heading`, `dribbling`, `goalkeeping`, `left_foot`, `right_foot` | `:82-108` |
| `PsychologicalLatents` (6) | `aggressiveness`, `emotional_control`, `work_rate`, `discipline`, `courage`, `composure` | `:110-135` |
| `CognitiveLatents` (7) | `game_reading`, `decision_making`, `risk_management`, `vision`, `anticipation`, `creativity`, `concentration` | `:137-163` |

All derive only `Clone, Copy`: no `Debug`, no `PartialEq`, no `Serialize`. Tests compare with `f32::to_bits` (`ds-db/src/lib.rs:154-165`). Even `Vault`'s `Debug` prints only identity and the number of cached players (`lib.rs:129-135`).

The two feet are two distinct performances (`:102-107`; test `feet_are_independent_performances`, `:288-297`). There are no composites: `aerial` and `set_pieces` were removed at `SIM_VERSION` 75 (`:30-35`).

### 1.3 Who derives and who fills the values

- **Raw derivation by key**: `PlayerLatents::from_key(world_seed, player)` uses `unit_from_key(world_seed, player_id, "<characteristic>")` (`:165-212`). `match_id` does not enter. The primitive is BLAKE3 in `ds-core/src/hash.rs:33-57`.
- **Role profiles**: `ds-db/src/profiles.rs` loads `L0-match/balance/profiles.json` with `include_str!` (`:21`, `:47-57`). Six roles: `goalkeeper`, `centre_back`, `full_back`, `central_midfielder`, `wide_midfielder`, `striker` (`:158-170`). Formula: `mix = 0.4 * family_key + 0.6 * characteristic_key`; `value = mean + spread * (2*mix - 1)`, clamped `[0.02, 0.98]` (`:86-94`). Strong foot follows `passing`, weak foot is a fraction of the strong one, `left_footed_share = 0.25` (`:95-110`).
- **Vault**: `ds-db/src/lib.rs:35-53`, with `identity = world_seed + match_id`, cache `BTreeMap<PlayerId, PlayerLatents>`, `roles`, `keys`, `profiles`. `latents_for` derives on first access and caches (`:103-120`); `register_roles` must be called first (`:68-76`); `register_keys` links the pitch place and real identity (`:78-83`).
- **L0, fixtures**: `tools/ds-fixtures/src/lib.rs:45-115`, eleven 4-4-2 starters and five on the bench; they are test data, not production (`:1-10`).
- **L1, squads**: `L1-season/crates/ds-roster/src/lib.rs:18-37` has `id`, `club`, `name`, `born`, `role`, `shirt`, `height_cm`, `weight_kg`; latents remain in `ds-db`. `make_squad` (`:42-84`) generates ids `club*100 + number`, age 17-35, name from `pack.player_name`, body from `profiles.body`. `players.json` overrides only `name`, `role`, `born` (`:69-80`; current file `[]`). `PlayerEntry` in `ds-world/src/lib.rs:161-177` confirms those three fields only.

### 1.4 Plane boundaries

- **Plane A → calculator**: `ds-calculator/src/lib.rs:52-118` exposes only 10 `Characteristic`s: `ExplosiveForce`, `MaximalForce`, `Acceleration`, `MaxSpeed`, `GameReading`, `DecisionMaking`, `RiskManagement`, `Finishing`, `LeftFoot`, `RightFoot`. Minimum door `Custodian::value` (`:162-166`). `Datum::Height`, `Weight`, `Fatigue`, `Crowding`, `NearestThreat` are Plane B (`:120-133`). Implementation in `ds-db/src/custodian.rs:20-55`; `Acceleration` returns 0.0 because it is not a root (`:49-52`).
- The orchestrator has private access to the 30 latents (`ds-orchestrator/src/lib.rs:1439-1443`) and a public method `characteristic(player, name)` for plugins (`:1197-1236`).
- **Plane B → views**: `ds-demo/src/pitchview.rs:139-154` shows letter, name, role, height, weight; `ds-demo/src/viewmodel.rs:1-11` forbids access to internal state and Plane A.
- **Plane C**: not implemented. No `Markup`, no interval estimate; only feature names in `tools/ds-testkit/src/feature.rs:61,103,134,142`.

### 1.5 Tests fixing the constraints

| Test | File and line | What it prevents |
|---|---|---|
| Latent derivation | `ds-db/src/latents.rs:225-297` | values changing by order, world, player or characteristic |
| Role profiles | `ds-db/src/profiles.rs:158-221` | indistinguishable or non-deterministic roles |
| Vault and keys | `ds-db/src/lib.rs:142-203` | a player changing value between home/away or between reads |
| Custodian | `ds-db/src/custodian.rs:63-82` | `finishing` and feet hardcoded to 0.0 |
| Anti-leak save | `ds-match/tests/cases/anti_leak.rs:15-23,61-85` | latent names in the save |
| ADR-112 anti-leak | `anti_leak.rs:130-215` | engine calling `latents_for(` or reading `.characteristic(` outside `World` and the declared sheet |
| L0 golden | `golden_l0.rs:15-44` | value/formula changes without updating golden and `SIM_VERSION` |
| Golden scenes | `golden_scenes.rs:1-21,39-66` | changes producing impossible movements in the same matches |
| Movement | `ds-orchestrator/tests/movement.rs:23-66` | height, weight and fatigue not changing acceleration and stride as declared |
| L1 squads | `ds-roster/tests/world_and_rosters.rs:16-32` | non-deterministic squads |

`SIM_VERSION` is 222 in `ds-match/src/save.rs:93`; compatibility at `:206`.

### 1.6 ADRs cited in the code

ADR-003, 017, 028, 029, 031, 034, 035, 041, 052, 063, 112, 113/114 are cited in the files indicated by the original report. **ADR-036 is not cited in any `.rs`**: it is doctrine, not code.

## 2. Only planned, debt or absent

1. **Realistic distributions**: `latents.rs:16-20` says values are uniform in `[0, 1)`; real ones are bell-shaped with a long tail; factors, correlations and distributions are L3 work (`L0.11 §11.1`). `profiles.rs:8-9` says current profiles are the declared prototype of the L3 generator. Today there is "random but sensible", not a statistical reconstruction.
2. **Plane C / scouting / `Markup`**: absent.
3. **Player editor**: `L3Editor` is only a feature enum in `ds-testkit/src/feature.rs:61,103,142`. No command, struct or API to write a latent.
4. **Single-player override**: `Vault` has `register_roles` and `register_keys`, not `set_latents`/`override`. The only editable numeric input is the role's common profile in `profiles.json`, which changes all players of that role.
5. **States without a trait**: `ds-model/src/player.rs:29-34` declares `confidence` and `morale` as states without an ADR-028 trait. The comment on `fatigue` is dated: fatigue enters `movement.json:20` and `ds-orchestrator/src/lib.rs:1425-1436`.
6. **Partial consumers**: `injury_proneness` has `#[allow(dead_code)]` in `latents.rs:59-63` but is read in `ds-orchestrator/src/lib.rs:1549`; the injuries module is missing (OI-60). `left_foot`/`right_foot` have a "no consumer yet" comment in `latents.rs:103-106` but are already served by `custodian.rs:43-44` and shot choice; the passing formula that uses them is missing.
7. **L1 biographical data without effect**: `born` and `shirt` are generated and saved, but `ds-roster/src/lib.rs:27` says age advances without effect until L2.

## 3. Minimal set to "recreate a real player" in the current code

1. Stable `PlayerId` and `world_seed`: without them the 30 values change (`hash.rs:33-57`, `latents.rs:165-212`).
2. A role, if you want to use the per-role generator: it is the key selecting `profiles.json` (`ds-db/src/lib.rs:110-119`, `profiles.rs:84-94`).
3. Visible body: `height_cm` and `weight_kg`. They are formula inputs (`ds-calculator/src/lib.rs:120-133`; `movement.json:20`).
4. State at kick-off: `condition`, `match_sharpness`, `fatigue`, `cognitive_fatigue`, `damage`, `confidence`, `morale`, `pressure_load` (`ds-model/src/player.rs:75-96,131-160`).
5. The complete hidden vector, or at least the roots with a consumer: today it is generated, not imported.
6. Foot coherence: strong and weak not two equal numbers (`profiles.rs:95-110`; test `:212-221`).
7. A seasonal identity key if the player appears in more matches: `register_keys` (`ds-db/src/lib.rs:78-83`; test `:142-173`).
8. No serialization of latents: every import path must go through vault/orchestrator and respect the anti-leak (`anti_leak.rs:61-85,130-215`).

Not essential in the current code: the name (display), the shirt number and birth year (no effect until L2), the role as a label *if* explicit latents are already supplied.

## 4. What would happen if real values were put in tomorrow

- There is nowhere to put them: a new controlled API on `Vault`/`Profiles` is needed; today the only source is key derivation.
- Derivation and determinism tests assume the same seed always gives the same value: an override must be modelled as part of the key/identity, not as mutable state.
- Anti-leak forbids latent names in the save and the engine reading them: an importer cannot expose them to views.
- Any value change altering matches requires a `SIM_VERSION` bump from 222, golden 42..51 regeneration and verification of golden scenes.
- The ADR-041/ADR-112 boundary remains: formulas in `ds-calculator`, values in `ds-db`, decision in `ds-orchestrator`. The importer sits upstream of the vault, not inside the engine.

I skipped: direct writing of the file by the agent (I did it myself) and reading the full text of ADRs outside the code; section 2 is deduced from comments in the sources.
