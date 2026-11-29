# Read-only investigation: logical fallacies in the four out-of-band rows (28 November 2026)

**Purpose.** The maintainer asked to treat `offsides` 6.77, `shots_on_target` 13.18, `throw_ins` 22.10 and `aerial_duels` 9.53 (SIM 233, measure 42..101) as **possible bugs**, looking for the logic error in the code generating them, not a new source and not calibration. This note is the final report of four parallel investigations, all **read-only**: no engine file, golden, seed, `SIM_VERSION` or measure was touched.

**Method and filter.** I followed the emitter → event → count chain (`tools/ds-reference`) for each metric and personally verified the decisive claims on the code, citing `file:line`. Mandatory LUNA filter: the **finger** is the event, the geometry, the tick counter; the **moon** is the same player/process, with cognitive, psychological, physical and technical identity and abilities, who reads the scene and chooses **how** to execute. Agency lies in the how, not in which gesture; no clamps, radii, windows or options are added to chase a row (A5-bis, preferences-010). Only perception gates (ADR-062) and the Laws of the game are legitimate.

**State of the disk.** During the investigation `HEAD` moved to SIM 233 (`8770141`, bookmark `bbf8825`). At the time of writing there are **nine modified uncommitted files**: SIM 234 in `ds-orchestrator/src/read.rs` (clearance forecast on shot read from the individual kick's power, with test `a_placed_shot_meets_the_blocker_the_strong_shot_outruns`), plus `ds-match/src/save.rs`, `CHANGELOG-SIM.md`, `STATE.md`, L0 golden and tests (`audit_fixes.rs`, `extra_time.rs`, `golden_l0.rs`, `support/mod.rs`, `season.rs`). They are not mine and do not enter the SIM 233 measure examined here; they may move `shots_on_target`.

## Summary

| Metric | Verdict | Fallacy found | impact on the row | Minimal action |
|---|---|---|---|---|
| `offsides` 6.77 | **Not a generator bug** | Two minor Law 11 violations (exemption on restarts; two definitions of "line") + already-known upstream causes | None explains +1.03 SD; RUN 101 closes the geometry | Do not touch the whistle; bisect SIM 222/225 if needed. Measure the two Law 11 exceptions separately |
| `shots_on_target` 13.18 | **Real bug + declared limit** | `form_wall` does not form the wall within 9.15 m of the goal, violating Law 13; the back-pass taken with the hands is not the goalkeeper's choice (ADR-122) | The bug explains the +2.85 over 228 (3.02 shots on target/m from indirect kicks, RUN 103) | Form the wall on the goal line; the 3.83 indirect kicks/m stays a DD with a source |
| `throw_ins` 22.10 | **Not an emission bug; a scenario error** | The model does not bring the ball to the flank: wide man ~10.35 m from the touchline with the ball central and imagined carry clamped; the clearance into the flank is valued as certain loss | Consistent with ~20 missing throw-ins: 2.11% of passes into the flank against Wyscout's 20.3% | Form DD: unhook the wide man from the block's shift **with** the ball; do not touch `out_of_play` |
| `aerial_duels` 9.53 | **Real perception bug** | The race for the high ball compares the player's distance to the **drop point** with the opponent's distance to the **current ball**: two different points | Explains why the second man does not start, no contest occurs and the `Duel` is not emitted; gap ≈4× | Compute `loose_rival_cm` on the same drop point; twin going through `decide_off_ball` |

---

## 1. `offsides` — no bug in the generator, two minor Law 11 exceptions

### Verified chain

- `L0-match/crates/ds-match/src/plugins/referee.rs:489-533` — `mark_offside_at_pass`: clears the marks (`:496`), fixes `offside_played` (`:497`), consumes `restart_pass` (`:498`) and exempts only corner/goal kick/throw-in via `rules::offside_exempt` (`:499-501`). It builds `opponents_x` from `self.spatial.agent`, i.e. **real positions**, not perceived ones (`:511-516`) and marks the taker's teammates with `offside_position` (`:517-530`).
- `referee.rs:284-300` — `offside_position`: `depth = |goal_x - x|`; `opp.get(1)` is the second opponent closest to goal, **goalkeeper included**; needs `in_their_half`, `depth(player) < depth(ball)` and `depth(player) < second_last`.
- Calls: `plugins/thought.rs:512` (pass), `thought.rs:1285` (shot), `plugins/technique.rs:205` (header).
- Whistle: `technique.rs:317-327` (aerial won by the taker and marked), `technique.rs:1045-1053` (loose ball), `technique.rs:1066-1080` (pass reception). A single `FreeKick { reason: "offside", offender, played_tick }` event in `referee.rs:459-484` (`:476-482`).
- After the whistle `set_pieces.rs:85-156` → `:48-66`: `pending = None`, marks cleared, `restart_pass = Some(FreeKick)`, `waiting`. The pass is not replayed.
- Count: `tools/ds-reference/src/engine.rs:93-98` (+1 per `FreeKick` with `reason == "offside"`) against `wyscout.rs:193-195` (`eventId 6`).
- Guards: `tests/cases/laws_hold.rs:293-341`, `tests/cases/audit_fixes.rs:126-178`, `read.rs:2224-2324`.

### Discarded hypotheses (with evidence)

- `skip(1)` on the goalkeeper: **not present** in `referee.rs:511-516` nor in `offside_position`; the remaining `skip(1)`s are in `duels.rs:416` and `set_pieces.rs:278,292,764,822,830,849`. SIM 230/232 had already corrected the kick readers.
- Double counting: one emission and one `c.add` per event.
- Perceived positions in the whistle: `read.rs:188-225` (`offside_to`) serves only the **passer's** choice; the referee reads real bodies. Confirms RUN 101.
- Inverted entity: `mark_offside_at_pass(:503-510)` uses the taker's team, `call_offside(:469-473)` gives the restart to the opponents, `technique.rs:1076` checks `home(by)==home(id)`, `agent()` excludes sent-off players.
- Post-hoc gate: none; the whistle is geometry at `played_tick`.

### Two real but minimal-scope fallacies

1. **Law 11 exemption lost on restarts.** I verified `thought.rs:348-350`: `if !matches!(chosen, ChosenAction::Pass { .. }) { self.restart_pass = None; }`. So a shot or clearance played directly from a corner/goal kick clears `restart_pass` *before* `play_shot` (`thought.rs:1285`) or `play_clearance` (`technique.rs:440`) call `mark_offside_at_pass`: `referee.rs:499-501`'s exemption no longer applies. It is a Law 11 violation, but needs a tap-in after a direct restart shot: rare.
2. **Two definitions of "line" in the same engine.** `state.rs:488-508` (`TeamView::last_line`) is the last outfield defender **without the goalkeeper**, projected by `ahead_ticks` (SIM 192); it feeds `choose_offer_place` (`offball.rs:724,771-779`), `act_target` and `mate_ball`. The whistle and `block_target` (`spatial.rs:965-966,987-999`) use the second-last **with** the goalkeeper. When they diverge, `last_line` is further back → it would **under**-call offside, i.e. the opposite sign to the excess.

### Why the row stays out

RUN 101 (`L0-CALIBRATION.md:578-610`): 404/404 authors beyond the real line at `played_tick`, SD 2.36 against the report's 2.40 — same distribution, only a translation; 295/404 (73%) were onside 3 seconds earlier and it is the line that retreats. With 1172 passes/match against 887 real (DD-82) and the forwards 50 cm from the line (SIM 225), the excess is consistent with volume and positioning, not an emission error. **There is no logical fallacy in the event generator explaining +1.03 SD.**

### Minimal correction (not implemented)

If you want to close only the provable rule violation: in `thought.rs:348-350` do not clear `restart_pass` before `play_shot`/`play_clearance`; let `mark_offside_at_pass` consume it as for the pass. No new number. Identical-scene guard: same tap-in and same line, only the first kick comes from a corner instead of open play. Behaviour change → DD, `SIM_VERSION`, golden, seeds, 42..101 measure. For the `offsides` row SIM 222 and SIM 225's contributions should be bisected, not the whistle touched.

---

## 2. `shots_on_target` — clean count, but the wall does not exist near the goal

### Verified chain

- The pass to the goalkeeper is a choice like any other: `thought.rs:94-100` includes the goalkeeper in `teammates`; `state.rs:379-427` puts him in the scene; `read.rs:1503-1525,1611-1615` creates `ChoiceKind::Pass(id)` for every teammate, without cost or reading of Law 12.
- Hands are a forced response: `ball.rs:353-372` → `keeper.rs:116-167` (`resolve_save`) → `is_back_pass_to` (`keeper.rs:47-57`: `shot.is_none()`, `!restart`, `!throw_in`, `receiver == gk`, passer a teammate) → `call_back_pass_offence` (`keeper.rs:63-107`). ADR-122:66-69 explicitly declares that "the goalkeeper's choice to play it with his feet does not yet exist".
- The spot is correct: `keeper.rs:79-85` → `referee.rs:221-227` (`indirect_free_kick`); `laws.json:8` `goal_area_depth_cm = 550`; a single `FreeKick` event (`keeper.rs:97-105`).

### The fallacy: `form_wall` gives up within 9.15 m

I read `set_pieces.rs:315-375`: `clear_the_spot` moves opponents away by `centre_circle_radius_cm = 915` (`laws.json:10`), then calls `form_wall`. In `set_pieces.rs:523-542`:

```rust
let distance_cm = f64::from(self.laws.law1.centre_circle_radius_cm);
...
if dist > range as f64 || dist <= distance_cm {
    return;
}
```

The `dist <= 915 cm` branch is treated as "wall impossible": no wall, no `Cover`, no `offball_due` (comparison `:588-614`). **IFAB Law 13.2** says the opposite: *"all opponents must remain at least 9.15 m (10 yds) from the ball, unless they are on their own goal line between the goalposts"*, and the FAQ adds that if the indirect kick is less than 9.15 m from the goal line defenders may stand on their own goal line. The engine does not implement the exception.

The case is typical of a back-pass inside the goal area: the kick starts 5.5 m from the line, always within 9.15 m. `shot_choice.json:5` gives `shot_range_cm = 3500`, so from 5.5 m the shot is always a very high-value option; without a wall, `shot_clear`/`worth_of` (`read.rs:863-879`) do not depress it. The test `a_free_kick_in_range_has_its_wall` (`set_pieces.rs:715-724`) covers only 18 m and the halfway line: it does not see the case.

### Why it gives ~3 extra shots on target

RUN 103: 230 indirect kicks over 60 matches = 3.83/m; 196 first kicks by the opponent are shots, 181 on target = **3.02/m** (86% accuracy against 56.3% overall). The 228→233 jump is 10.33 → 13.18 (+2.85), i.e. the entire excess. The shot is **new**, not double: `set_pieces.rs:163-232` → `thought.rs:331-350,536-548,1183-1304` → a single `Shot` in `fact.rs:134-154`; the first-kick goal is refused by Law 10 (`ball.rs:217-235`). The `on_target` flag and the crossing use the same mirror (`lib.rs:607-616`, `calculator/laws.rs:51-53`), and block subtraction in `engine.rs:42-127` is correct (pass blocks carry `pass:true`, `technique.rs:784,1205`).

### Verdict and minimal correction

- Count, geometric flag, double events, kick spot: **correct** (RUN 103, DD-92).
- 3.83 back-passes/match: **declared model limit** (ADR-122:66-69) + passer not reading Law 12: goes to DD with its own source, not calibrated by looking at the band.
- Wall absent within 9.15 m: **Law 13 reading bug**, the mechanical cause of the excess.

Minimal correction (not implemented): in `set_pieces.rs:540`, instead of returning for `dist <= distance_cm`, form the wall on the goal line reusing `goal_half_width_cm`, `wall_cover_cm`, `BODY_RADIUS_CM` and the `place_for_restart`/`Cover`/`offball_due` machinery already in `:588-614`. No new number, no clamp on choices. Guard: twin with same spot at 5.5 m, same goalkeeper and same defenders — before empty wall, after men on the goal line covering the part of the mouth not covered by the goalkeeper; keep the halfway-line twin. Behaviour change → `SIM_VERSION`, changelog, golden and 42..101 measure.

---

## 3. `throw_ins` — correct emission, but the model does not bring the ball to the flank

### Verified chain

- Tick: `state.rs:1016-1041` saves `prev_ball`, moves ball and bodies, then the checks; integration in `spatial.rs:1309-1326` and `FineBall::tick_steps:320-349` (no clamp on y).
- Two exit call sites per tick: `state.rs:1032` and `plugins/technique.rs:1213-1239`, with `restart_if_out` running before `meet_ball_in_air`/`control_loose_ball` (`state.rs:1041-1045`).
- Geometric rule `out_of_play` (`referee.rs:158-206`): whole ball (`r = BALL_RADIUS_CM`), **y before x**, side `last.other()`, point `x.clamp(100, length-100)`. Verified.
- `last` = carrier → deflected → played → possession (`referee.rs:699-726`); `ThrowIn` emitted only if `call_restart` finds a taker (`referee.rs:727-744`, `set_pieces.rs:85-156`, `restart_taker` at `:242-307`). I verified that for `ThrowIn` the taker is always `Some`: `set_pieces.rs:272-284` chooses the wide/full back from the same half, with `map_or(nearest, ...)`.
- Count: `engine.rs:91` against `wyscout.rs:185-188`.

### Discarded hypotheses

- Wrong geometry: no (whole ball and y precedence declared, SIM 228/STATE.md:32). DD-94's centre/edge question concerns the reported **point**, not the count.
- Lattice consuming the ball: no. Three independent RUNs: 1061/1061 (RUN 20), 0 unwhistled exits (RUN 37), 1365/1365 (RUN 65).
- Reassignment to the wrong team: no; the counter counts the event type.
- Emission as corner/goal kick: no; corners 7.67 against 10.30 and goal kicks 16.38 against 17.15 are in band. The deficit is only on `throw_ins`.

### The fallacy: scenario error, not rule error

The engine generates `ThrowIn` only as a physical side-effect of a kick ending out of play; there is no "send it out" gesture to choose with LUNA (DD-94/RUN 87). A lateral exit can only arise from:

- the clearance explicitly into the flank from `read.rs:1289-1311` (`out_cm = 300`), which however is valued as **certain loss** `ThoughtBalance::expected(0.0, 0.0, loss, risk_appetite)` at `:1301` — so it is rational not to choose it while alternatives remain;
- a passing error when the ball is **already** near the line.

But the model does not bring the ball near the line while it is central. I verified `shape.rs:169-171` (in `ds-match`, not `ds-orchestrator`): `shift = (ball_y - width/2) * ball_side_shift_milli / 1000`; with `block.json:4-5` (`width_in_possession_cm = 4730`) and `role.width = 1000`, the wide man sits at `(3700/2 + 4730/2) = 5765` cm, i.e. **10.35 m** from the touchline with the ball central, and only comes towards the edge when the ball is already on his side. Moreover `read.rs:529-532` clamps the imagined carry point to `y ∈ [100, width-100]`: even the carry choice cannot imagine the byline. Pass drift is `distance · error · contact · foot_side` (`lib.rs:873-902`): with a receiver 10 m from the line the error is not enough to go out.

Historical measure (`target/opencode-log.md:30`): ball in the flank **2.93%** of ticks, passes ending in the flank **2.11%**, against Wyscout's **20.3%**. With ~1172 passes/match, 2.11% gives ~25 wide passes against ~180 real: the ~155-pass deficit in the flank zone is consistent with ~20 fewer throw-ins.

### Verdict and minimal correction

It is neither a counting bug nor an `out_of_play` bug (three RUNs disproved it). It is a **structural model cause**, interwoven with DD-94/OI-100 (the report records the interruption, not the action) and with a formation choice with a declared source (Metrica, `block.json:16`). It is not closed by a clamp nor by a "send it out" gesture (A5-bis).

Minimal correction (not implemented), to submit as a DD: bring the ball into the flank **before** the choice, unhooking the wide man's position from the block's lateral shift **when his team has the ball** — the `wide` role already exists and `shape.rs:171` reads it from `role.width`; keep shift 0.27 only for the block without the ball. Identical-scene twin: same carrier, same pressure, only the ball's side changes; the wide man must stay within passing range. Weaker, perception-only alternative: remove the clamp at `read.rs:531` on the imagined carry. 42..101 measure, no value chosen by looking at the band.

---

## 4. `aerial_duels` — perception bug: the race uses two different points

### Correction to an earlier note

`research_notes/.../righe_fuori_banda.md:91` had written "38.14 Wyscout rows ÷ ~2 ≈ 19 contests". It is a **double halving, wrong**. I verified `L0-match/reference/serie-a-2017-18.json:5-8`: *"Wyscout records a duel once for each player; the count is halved to give one per contest"* and `L0-CALIBRATION.md:892-894`: 28,985 records ÷ 380 matches = 76.28 rows, halved to 38.138. So **38.14 is already contests/match**; the real gap is 9.53 against ~38 (≈4×). `engine.rs:74-76` counts 1 `Duel{aerial:true}` per contest: the same unit as the band. The note has been corrected.

### Verified chain

1. Flight: `plugins/thought.rs:422-526` (loft/pass), `ds-orchestrator/src/lib.rs:824-927` (`resolve_pass`, `lift` at `:919`), `technique.rs:440-507` → `lib.rs:1002-1054` (`clear_loft` at `:1051`), `spatial.rs:1087-1098` (`set_ball_in_flight`), `state.rs:1027`.
2. Reading the flight: `thought.rs:629-645` (`air_drop` = drop point at `height_ref_cm`), `thought.rs:782-838` (`against`), `thought.rs:947-997` (`loose_ball: Target` with `distance_cm`, `rank`).
3. Second man: `offball.rs:401-466` (`goes_for_loose_ball`), `offball.rs:387-396` (`first_to_it`), `behaviour.rs:95-100` (rank 0 always; rank 1 only if `game_reading > 0,5 && first`).
4. Physical contest: `technique.rs:252-312` (`meet_ball_in_air`), `aerial_contenders` at `:50-119`, `lib.rs:699-738` (`aerial_reach_cm`, `resolve_aerial`).
5. Event: `technique.rs:300-311` emits `Duel` with `aerial:true` **only if** `contenders.len() > 1`. Verified.
6. Count: `engine.rs:74-76`.

### The fallacy: two reference points in the same race

I read `thought.rs:999-1004`:

```rust
loose_rival_cm: other.players.iter()
    .filter_map(|q| self.perceived(id, q.id))
    .map(|at| distance_squared(at, ball).isqrt())   // ball = CURRENT position (thought.rs:610)
    .min(),
```

and `offball.rs:387-396`:

```rust
s.loose_rival_cm.is_none_or(|rival|
    ds_calculator::thought::ThoughtBalance::load().race(
        t.distance_cm.max(0) as f64, pace, rival.max(0) as f64) > 0.5)
```

`ball` is the **current** position (`thought.rs:610`), but `t.distance_cm` is `distance_squared(me, d)` with `d = against = air_drop` (`thought.rs:788`, `:993`): the **landing point**. On a 30-50 m loft, `d` is 30-50 m from the carrier while `ball` is under his feet. `race` (`ds-calculator/src/thought.rs:114-119`) requires `theirs > mine` for `first` to be true: if someone pressures the kicker (3-10 m), the second man — 15 m from the drop point but with the opponent "3 m away" in the scene — **does not start**, even though the opponent is 40 m from the drop point.

The existing twin is blind to the defect: `offball.rs:1038-1051` builds the scene by hand with `loose_rival_cm: Some(1500)` and the comment "the same rival **at the drop point**", so it always passes without going through `decide_off_ball`. Same defect in SIM 192's branches at `offball.rs:424-430` and `:444-465`.

With `goes_for_loose_ball(1, …)` (`behaviour.rs:95-100`), only rank 0 starts unconditionally; the second — the source of contests — is zeroed by the false race. Result: a single contender, `technique.rs:300` does not emit the `Duel`. It is consistent with ADR-081:15-16 (66 aerial duels/match, 61 won by one man alone) and with ADR-081's "C" (SIM 164) having moved the metric little. It also affects the 40.8% of the engine's duels arising from `Pressure` (`L0-CALIBRATION.md:239-241`): precisely the cases in which the opponent is near the ball and the false race is most skewed.

### Discarded hypotheses

Lost/cross-tick slot (RUN 86: at most +0.43/m); `resolve_aerial` before arrival (called on already-reached small-step positions, `technique.rs:276-296`); instant clearance (`play_clearance` puts it in flight, `technique.rs:488-489`); expired `Pending` (has no expiry); 1-tick window (SIM 205 extended it to all small steps); comparison between different units (excluded, see correction above).

### Verdict and minimal correction

It is a **perception/reading bug**, not a definition and not calibration: the player compares his own distance to the point he read with the opponent's distance to a different point. It involves no `SIM_VERSION`, radii, windows or new gates (A5-bis); it does not touch `resolve_aerial` (which has its guard in `lib.rs:2489-2518`) nor the count.

Minimal correction (not implemented): in `decide_off_ball`, compute `loose_rival_cm` using **the same `d` (`against`)** used for `t.distance_cm` when the loose ball is high; for a ground ball `ball` remains. Keep `self.perceived(id, q.id)` (ADR-062 gate). `first_to_it` and `goes_for_loose_ball` stay unchanged: it is the scene that is read wrongly. Minimal guard: same ball in flight, same drop point, same perceived opponent; move only the ball's *current* position near the opponent — before the second man does `Hold`, after `GoToBall`. Add a twin that really goes through `decide_off_ball`.

---

## 5. Operational conclusion

1. **Two real, localised bugs** with minimal correction and guard: the wall on the goal line (Law 13, `set_pieces.rs:540`) and the aerial race's two points (`thought.rs:999-1004` vs `offball.rs:387-396`).
2. **Two rows are not generator bugs**: `offsides` has a geometrically correct whistle (RUN 101) and only two minimal-scope Law 11 violations; `throw_ins` has correct emission and count and a structural scenario cause that goes to DD, not to a clamp.
3. Every behaviour change requires a DD with LUNA and real match, `SIM_VERSION`, changelog, golden, seeds and a `ds-reference 42..101` measure; no value may be chosen by looking at the band (A5-bis).
4. This investigation did not run the engine nor measure the effects of the corrections: the impact estimates (+2.85 shots on target/match, ~20 throw-ins, ≈4× duels) are those already documented in RUN 103/20/86, not new measures.

I skipped: running `cargo`/tests and quantitative probes (read-only constraint), reading licence PDFs in full and empirically verifying the two Law 11 exceptions. Risk: `read.rs` contains uncommitted SIM 234; if committed, the `shots_on_target` section must be reread with the new measure, because the clearance forecast by power may move precisely that row.
