# L0 — the recheck (2026-11-15)

**What this is.** Phase 1 of the maintainer's mandate of 2026-11-15 (*"complete L0"*): every entry declared in the documents compared with the code and tests of `main` at `a343b05` (`SIM_VERSION` 114). No football change. Corrections are in phase 2; missing football in phase 3 (`plans/L0-CLOSE.md`).

## 1. The bookmark, the version, the tests

| Entry | Declared state | Real state (proof) | What to do |
|---|---|---|---|
| E4b bookmark | `STATE.md`: LCV `de71d3e` | `git log`: HEAD `a343b05` is the bookmark, the previous commit is `de71d3e` | nothing |
| `SIM_VERSION` | `STATE.md`, `CHANGELOG-SIM.md`: 114 | `ds-match/src/save.rs`: 114; the two goldens pass on glibc, musl and Windows (113) | nothing |
| Test count | `README.md` (badge and text), `doctrine/_index.md`: 448 | `cargo test --workspace`: 448 passed (SIM 114, 2026-11-15); 440 after phase 2, which removed the event-bus and referee tests | `STRUCTURE.md` and `CONTRIBUTING.md` do not report the number: nothing to align |
| Crate count | `_index.md`: 13 | `Cargo.toml` `members`: 13 | nothing |

## 2. The open OIs (23)

| OI | Declared state | Real state (proof) | What to do |
|---|---|---|---|
| OI-7, OI-8 | L2 scouting | does not touch L0 | remain, for L2 |
| OI-27 | the coach's intention, first form | partly superseded: ADR-059 steps 1 and 2 done (104: the with-ball form, weighted by discipline); step 3 remains (quick instructions and transitions) | close OI-27 referring to ADR-059 step 3, which goes into the plan |
| OI-31 | the event spec diverges | true: `specs/05-match-events.md` does not name `KickOff`, `SecondHalf`, `Instruction` (33 types in `ds-stats/src/event.rs`'s enum) | phase 2: align the spec with the enum |
| OI-38 | three ruleset decisions deferred to L1 | true | remains, for L1 |
| OI-40 | `ds-core`'s event bus without consumers | true: `event_bus` is not used outside `ds-core`; `ObservationEvent`s have `drain_observations` but nobody drains them during a match | phase 2: remove `ds-core`'s bus (default declared in the OI), identical golden |
| OI-49 | navigation documents age | true: `design/ARCHITECTURE.md` (71 lines with `rng`/`dice`/`pcfm`/`Streams.`), `design/CODE_TOUR.md` (30), `doctrine/GLOSSARY.md` (22) | phase 2: reread them against the code |
| OI-55 | `Referee.strictness`/`consistency` to remove | true: `ds-model/src/referee.rs` has and validates them | phase 2: remove them, identical golden (if it changes, phase 3) |
| OI-64 | the body relative to the ball | true | phase 3, entry 9 |
| OI-69 | the tax on donations | maintainer's | remains |
| OI-70 | the other clouding factors | true: no reader for declining concentration, composure, courage | phase 3, entry 8 |
| OI-85 | `choice.json` survives ADR-052 | partly true: `perception_floor`, `perception_range` have no readers outside comments | phase 2: remove fields without a reader |
| OI-90 | dead fields | true: `PassContext.receiver_freedom_cm` written and never read; `shot_choice.json` `shot_distance_ref_cm`, `shot_cone_ref`, `carry_salience`, `other_side_factor` (L0-CLOSE step 3 says removed: it is not), `loft_salience`, `loft_max_cm` without a reader | phase 2: remove them |
| OI-94 | `ds-match` has more than one reason to change | true (ADR-041 defers the split) | phase 5, after the maintainer's ok |
| OI-98 | own goals and the offside line | partly superseded: 113 and 114 ground the reading of the line (offside 2.97 against 4.26); own goals 0.32 against 0.10 | remains, first action: one own goal from SIM 114 tick by tick |
| OI-99 | the golden on several systems | Linux glibc and musl, Windows UCRT64 (113) done | remains for macOS and ARM64; command in phase 5 |
| OI-100 | play too precise | true (114: completed passes 96%, shots on target 56%) | phase 3, entry 3 and phase 4 |
| OI-101 | long stoppage by doctrine | true (114: 5.5 and 5.1 min) | phase 4 |
| OI-102 | the second man on high balls | true (114: aerial duels 11.3 against 38.1) | phase 3, entry 9 |
| OI-103 | protection and dribbling | true (114: completed dribbles 8.7 against 16.0) | phase 3, entry 9 |
| OI-104 | the sources of perception error | partly superseded: approved, (b) done in 114 | update: (a) and (c) remain, after memory |
| OI-105 | the answers on 10h | true; the coin toss approved (*"let's proceed"*, 2026-11-15) as a match input | update |
| OI-106 | the scene only from the cone and memory | true: `state.rs` `decide_off_ball` `rank`, `loose_rival_cm`, `cutters` read the whole team | phase 3, entries 1 and 2 |

## 3. L0-CLOSE's steps

| Step | Declared state | Real state (proof) | What to do |
|---|---|---|---|
| 1-9 | done | their tests are in the green suite (448); the repertoire (`tests/repertoire.rs`) green, the penalty declared rare | nothing; step 3: `other_side_factor` was not removed (OI-90) |
| 10a-10c, 10g | done | twins present (`design/ACTIONS.md` catalogue) | nothing |
| 10d the goalkeeper | partly | positioning at the shot, the depth read, coming out on the pass: without a cause | phase 3, entry 9 |
| 10e the body | the jump's timing open | true | phase 3, entry 9 |
| 10f the coach in the match | planned substitutions | true: no substitution decided during the match | phase 3, entry 6 |
| 10h | to do | extra time and penalties never played (`MatchRules.extra_time`, `penalty_shootout` without a reader); the wall absent; `Injury` never emitted | phase 3, entries 4-7 |
| ADR-057 (step 10 also closes here) | to do | `CHARACTERISTICS-AND-ABILITIES.md` §8 to verify row by row; `injury_proneness` generated without a consumer | phase 3, entry 7 (its consumer) and phase 4 |
| 11 | in progress | latest measure 114 (table in `CHANGELOG-SIM.md`) | phase 4 and phase 5 |

## 4. The ADRs touching L0

| ADR | State | Does the code respect it? | What to do |
|---|---|---|---|
| All | 55 accepted; none proposed (gate B6) | — | — |
| ADR-035 (no dice) | accepted | yes: no random-number stream in the simulation (gate B9, `clippy.toml`) | nothing |
| ADR-041 (the `ds-match` split deferred) | accepted | yes, the split is not done (OI-94) | phase 5 |
| ADR-052 (every player thinks) | accepted | partly: three off-ball thinking readings see the real field (OI-106) | phase 3, entry 2 |
| ADR-059 (the coach speaks) | accepted | steps 1-2 yes; step 3 to do | phase 3, entry 6 (step 3 first) |
| ADR-062 (you do not see exactly) | accepted, magnitude approved | (b) yes (114); (a) and (c) no: memory is missing (MD-40) | phase 3, entries 1 and 3 |

## 5. The documents against the code

| Document | Divergence | What to do |
|---|---|---|
| `specs/05-match-events.md` (OI-31) | of the enum's 33 types, `KickOff`, `SecondHalf`, `Instruction` are missing; `Slip` and `ControlError` are no longer in the spec (the second half of the OI is superseded) | phase 2 |
| `design/ARCHITECTURE.md`, `design/CODE_TOUR.md`, `doctrine/GLOSSARY.md` (OI-49) | speak of random streams, dice and `pcfm` names superseded by ADR-035 and ADR-032 | phase 2 |
| `specs/01-rng.md`, `specs/08-random-events.md` | describe the case ADR-035 removed | phase 2: mark them superseded, with the pointer |

## 6. Dead code and residue

| Entry | Proof | What to do |
|---|---|---|
| `Referee.strictness`, `consistency` (OI-55) | only declared and validated in `ds-model/src/referee.rs` | remove |
| `choice.json` `perception_floor`, `perception_range` (OI-85) | no reader | remove |
| `shot_choice.json` six fields (OI-90) | no reader | remove |
| `PassContext.receiver_freedom_cm` (OI-90) | written, never read | remove |
| `ds-core`'s event bus (OI-40) | no consumer | remove |
| `injury_proneness` | generated, no consumer in the match | not dead: waits for its consumer (phase 3, entry 7) |

## 7. `balance/`'s parameters and their grade (decision 5)

Parameters in `SOURCES.md`: 213 (after phase 2, which removed eight parameters without a reader); leaves of role profiles: 168, all grade 3. **Total: 381 parameters; grade 1: 25; grade 2: 0; grade 3: 356.** (SIM 119: plus 12 leaves, `courage` and `composure` in the six roles, grade 3: 393 and 368.)

| file | parameter | value | status in SOURCES.md | grade |
|---|---|---|---|---|
| `ball.json` | `gravity_cm_per_tick2` | 10 | undocumented | 3 |
| `ball.json` | `air_friction_milli` | 990 | undocumented | 3 |
| `ball.json` | `ground_friction_milli` | 957 | undocumented | 3 |
| `ball.json` | `stop_threshold_cm_per_tick` | 1 | undocumented | 3 |
| `block.json` | `depth_in_possession_cm` | 4500 | undocumented | 3 |
| `block.json` | `depth_out_of_possession_cm` | 3200 | undocumented | 3 |
| `block.json` | `width_in_possession_cm` | 6000 | undocumented | 3 |
| `block.json` | `width_out_of_possession_cm` | 4000 | undocumented | 3 |
| `block.json` | `line_behind_ball_in_possession_cm` | 3000 | undocumented | 3 |
| `block.json` | `line_behind_ball_out_of_possession_cm` | 1500 | undocumented | 3 |
| `block.json` | `line_min_cm` | 1000 | undocumented | 3 |
| `block.json` | `line_max_in_possession_cm` | 5800 | undocumented | 3 |
| `block.json` | `line_max_out_of_possession_cm` | 4500 | undocumented | 3 |
| `block.json` | `ball_side_shift_milli` | 600 | undocumented | 3 |
| `block.json` | `high_block_line_cm` | 1200 | explained, no source | 3 |
| `block.json` | `low_block_line_cm` | 1500 | explained, no source | 3 |
| `block.json` | `width_change_milli` | 200 | explained, no source | 3 |
| `carry.json` | `carry_distance_cm` | 1000 | undocumented | 3 |
| `carry.json` | `carry_stop_from_goal_cm` | 1650 | sourced | 1 |
| `choice.json` | `reading_weight` | 0.5 | undocumented | 3 |
| `choice.json` | `risk_weight` | 0.5 | undocumented | 3 |
| `choice.json` | `decision_bias` | 0.2 | arbitrary, declared | 3 |
| `choice.json` | `floor` | 0.5 | undocumented | 3 |
| `choice.json` | `clarity_threshold` | 0.25 | undocumented | 3 |
| `duel.json` | `reach_cm` | 120 | explained, no source | 3 |
| `duel.json` | `retry_ticks` | 50 | explained, no source | 3 |
| `duel.json` | `defender_tackling_milli` | 450 | undocumented | 3 |
| `duel.json` | `defender_explosive_milli` | 200 | undocumented | 3 |
| `duel.json` | `defender_force_milli` | 200 | undocumented | 3 |
| `duel.json` | `defender_body_milli` | 100 | undocumented | 3 |
| `duel.json` | `carrier_first_touch_milli` | 450 | undocumented | 3 |
| `duel.json` | `carrier_explosive_milli` | 200 | undocumented | 3 |
| `duel.json` | `carrier_force_milli` | 200 | undocumented | 3 |
| `duel.json` | `carrier_body_milli` | 200 | undocumented | 3 |
| `duel.json` | `loose_margin_milli` | 40 | undocumented | 3 |
| `duel.json` | `loose_speed_cm_per_tick` | 50 | undocumented | 3 |
| `duel.json` | `slide_reach_milli` | 1400 | explained, no source | 3 |
| `duel.json` | `slide_bonus_milli` | 80 | undocumented | 3 |
| `duel.json` | `slide_recovery_ticks` | 60 | explained, no source | 3 |
| `duel.json` | `shield_force_milli` | 150 | undocumented | 3 |
| `duel.json` | `shield_body_milli` | 100 | undocumented | 3 |
| `duel.json` | `dribble_dribbling_milli` | 500 | undocumented | 3 |
| `duel.json` | `dribble_explosive_milli` | 250 | undocumented | 3 |
| `duel.json` | `dribble_body_milli` | 200 | undocumented | 3 |
| `duel.json` | `beaten_ticks` | 80 | explained, no source | 3 |
| `duel.json` | `answer_trust_milli` | 250 | explained, no source | 3 |
| `duel.json` | `standing_salience_milli` | 600 | undocumented | 3 |
| `duel.json` | `slide_salience_milli` | 900 | undocumented | 3 |
| `duel.json` | `jockey_salience_milli` | 500 | undocumented | 3 |
| `duel.json` | `foul_threshold_milli` | 800 | undocumented | 3 |
| `duel.json` | `foul_slide_milli` | 300 | undocumented | 3 |
| `duel.json` | `foul_behind_milli` | 350 | undocumented | 3 |
| `duel.json` | `foul_temper_milli` | 500 | undocumented | 3 |
| `duel.json` | `foul_speed_milli` | 200 | undocumented | 3 |
| `duel.json` | `foul_technique_milli` | 200 | undocumented | 3 |
| `duel.json` | `speed_ref_cm_per_tick` | 90 | undocumented | 3 |
| `duel.json` | `area_slide_caution_milli` | 250 | explained, no source | 3 |
| `duel.json` | `booked_slide_caution_milli` | 150 | explained, no source | 3 |
| `duel.json` | `jump_ref_cm` | 55 | explained, no source | 3 |
| `duel.json` | `hands_reach_cm` | 70 | explained, no source | 3 |
| `duel.json` | `header_speed_cm_per_tick` | 130 | undocumented | 3 |
| `duel.json` | `aerial_heading_milli` | 400 | undocumented | 3 |
| `duel.json` | `aerial_jump_milli` | 300 | undocumented | 3 |
| `duel.json` | `aerial_force_milli` | 150 | undocumented | 3 |
| `duel.json` | `aerial_height_milli` | 150 | undocumented | 3 |
| `duel.json` | `keeper_hands_bonus_milli` | 300 | undocumented | 3 |
| `fatigue.json` | `effort_ref_cm_per_tick` | 90.0 | undocumented | 3 |
| `fatigue.json` | `rest_effort` | 0.02 | explained, no source | 3 |
| `fatigue.json` | `half_time_recovery` | 0.3 | sourced | 1 |
| `fatigue.json` | `match_profile` | … | derived | 1 |
| `fatigue.json` | `match_ticks` | 54000.0 | undocumented | 3 |
| `fatigue.json` | `late_high_intensity_decline` | 0.3 | derived | 1 |
| `fatigue.json` | `late_top_speed_decline` | 0.04 | derived | 1 |
| `influence.json` | `w_space` | 100 | undocumented | 3 |
| `influence.json` | `w_skill` | 40 | undocumented | 3 |
| `influence.json` | `w_cost` | 20 | undocumented | 3 |
| `influence.json` | `w_red` | 50 | undocumented | 3 |
| `influence.json` | `space_threshold_cm` | 2000 | explained, no source | 3 |
| `influence.json` | `pressure_radius_cm` | 500 | explained, no source | 3 |
| `influence.json` | `pressure_exit_milli` | 1300 | explained, no source | 3 |
| `keeper.json` | `positioning_range_cm` | 3000 | undocumented | 3 |
| `keeper.json` | `advance_cm` | 400 | undocumented | 3 |
| `keeper.json` | `support_gap_cm` | 2500 | explained, no source | 3 |
| `keeper.json` | `support_max_cm` | 2200 | explained, no source | 3 |
| `keeper.json` | `depth_share_milli` | 500 | explained, no source | 3 |
| `kick.json` | `speed_ref_cm_per_tick` | 340.0 | undocumented | 3 |
| `kick.json` | `speed_power_base` | 0.5 | undocumented | 3 |
| `kick.json` | `speed_explosive_base` | 0.6 | undocumented | 3 |
| `kick.json` | `error_ref_rad` | 0.062 | sourced | 1 |
| `kick.json` | `pass_error_ref_rad` | 0.08 | derived | 1 |
| `kick.json` | `throw_speed_cm_per_tick` | 180.0 | explained, no source | 3 |
| `kick.json` | `throw_max_cm` | 3500 | explained, no source | 3 |
| `kick.json` | `error_power_gain` | 1.0 | undocumented | 3 |
| `kick.json` | `error_pressure_rad` | 0.08 | undocumented | 3 |
| `kick.json` | `run_error_rad` | 0.15 | arbitrary, declared | 3 |
| `kick.json` | `run_speed_ref_cm_per_tick` | 80.0 | undocumented | 3 |
| `kick.json` | `vertical_share` | 2.0 | explained, no source | 3 |
| `kick.json` | `aim_low_cm` | 40 | explained, no source | 3 |
| `kick.json` | `aim_high_cm` | 200 | explained, no source | 3 |
| `kick.json` | `pass_arrive_cm_per_tick` | 60.0 | explained, no source | 3 |
| `kick.json` | `clear_length_cm` | 4000 | explained, no source | 3 |
| `kick.json` | `clear_loft` | 0.35 | explained, no source | 3 |
| `kick.json` | `loft_ticks_per_10m` | 6.0 | explained, no source | 3 |
| `latency.json` | `base_ticks` | 7 | sourced | 1 |
| `latency.json` | `decision_bias` | 1.0 | explained, no source | 3 |
| `latency.json` | `crowd_weight` | 0.5 | explained, no source | 3 |
| `latency.json` | `threat_weight` | 0.5 | explained, no source | 3 |
| `laws.json` | `reckless_speed_milli` | 600 | explained, no source | 3 |
| `laws.json` | `excessive_speed_milli` | 1150 | explained, no source | 3 |
| `laws.json` | `dogso_distance_cm` | 2500 | explained, no source | 3 |
| `laws.json` | `penalty_spot_cm` | 1100 | explained, no source | 3 |
| `laws.json` | `penalty_area_depth_cm` | 1650 | undocumented | 3 |
| `laws.json` | `penalty_area_half_width_cm` | 2016 | undocumented | 3 |
| `laws.json` | `goal_area_depth_cm` | 550 | sourced | 1 |
| `laws.json` | `goal_area_half_width_cm` | 916 | sourced | 1 |
| `laws.json` | `centre_circle_radius_cm` | 915 | sourced | 1 |
| `laws.json` | `goal_half_width_cm` | 366 | sourced | 1 |
| `movement.json` | `accel_min_cm_per_tick2` | 2.5 | undocumented | 3 |
| `movement.json` | `accel_max_cm_per_tick2` | 5.0 | undocumented | 3 |
| `movement.json` | `top_speed_min_cm_per_tick` | 75.0 | undocumented | 3 |
| `movement.json` | `top_speed_max_cm_per_tick` | 100.0 | undocumented | 3 |
| `movement.json` | `decel_min_cm_per_tick2` | 3.5 | undocumented | 3 |
| `movement.json` | `decel_max_cm_per_tick2` | 6.0 | undocumented | 3 |
| `movement.json` | `turn_share_min` | 0.6 | explained, no source | 3 |
| `movement.json` | `turn_share_max` | 1.0 | explained, no source | 3 |
| `movement.json` | `with_ball_share_min` | 0.75 | explained, no source | 3 |
| `movement.json` | `with_ball_share_max` | 0.95 | explained, no source | 3 |
| `movement.json` | `touch_steps_max` | 6.0 | explained, no source | 3 |
| `movement.json` | `step_hz` | 4.0 | explained, no source | 3 |
| `movement.json` | `reposition_ticks` | 30.0 | explained, no source | 3 |
| `movement.json` | `work_rate_floor` | 0.6 | sourced | 1 |
| `movement.json` | `weight_ref_kg` | 78 | undocumented | 3 |
| `movement.json` | `height_ref_cm` | 180 | undocumented | 3 |
| `movement.json` | `fatigue_coefficient` | 0.5 | sourced | 1 |
| `movement.json` | `fatigue_floor` | 0.5 | sourced | 1 |
| `obstacles.json` | `goal_half_width_cm` | 366 | undocumented | 3 |
| `obstacles.json` | `goal_height_cm` | 244 | undocumented | 3 |
| `obstacles.json` | `post_radius_cm` | 6 | undocumented | 3 |
| `obstacles.json` | `crossbar_thickness_cm` | 6 | undocumented | 3 |
| `obstacles.json` | `elasticity_num` | 8 | undocumented | 3 |
| `obstacles.json` | `elasticity_den` | 10 | undocumented | 3 |
| `offball.json` | `hold_salience_milli` | 300 | undocumented | 3 |
| `offball.json` | `proximity_ref_cm` | 1500 | undocumented | 3 |
| `offball.json` | `second_reader_milli` | 600 | undocumented | 3 |
| `offball.json` | `challenge_salience_milli` | 1300 | undocumented | 3 |
| `offball.json` | `keeper_box_depth_cm` | 1650 | sourced | 1 |
| `offball.json` | `keeper_box_half_width_cm` | 2016 | sourced | 1 |
| `offball.json` | `mark_radius_cm` | 300 | explained, no source | 3 |
| `offball.json` | `offer_step_cm` | 600 | explained, no source | 3 |
| `offball.json` | `onside_margin_cm` | 50 | explained, no source | 3 |
| `offball.json` | `mark_salience_milli` | 800 | undocumented | 3 |
| `offball.json` | `mark_zone_cm` | 1200 | explained, no source | 3 |
| `offball.json` | `mark_gap_cm` | 150 | explained, no source | 3 |
| `offball.json` | `cover_depth_cm` | 700 | explained, no source | 3 |
| `offball.json` | `lane_step_cm` | 300 | explained, no source | 3 |
| `offball.json` | `discipline_floor_milli` | 500 | explained, no source | 3 |
| `offball.json` | `ball_reach_base_milli` | 600 | undocumented | 3 |
| `offball.json` | `ball_reach_gain_milli` | 800 | undocumented | 3 |
| `offball.json` | `block_height_cm` | 180 | explained, no source | 3 |
| `offball.json` | `block_rebound_milli` | 300 | explained, no source | 3 |
| `profiles.json` | `left_footed_share` | 0.25 | explained, no source | 3 |
| `profiles.json` | `weak_foot_ratio` | [0.6, 0.15] | explained, no source | 3 |
| `profiles.json` | `family_weight` | 0.4 | derived | 1 |
| `profiles.json` | `roles` | … | undocumented | 3 |
| `reception.json` | `speed_base_cm_per_tick` | 150 | explained, no source | 3 |
| `reception.json` | `speed_passing_bonus_cm_per_tick` | 150 | explained, no source | 3 |
| `reception.json` | `loose_control_radius_cm` | 100 | arbitrary, declared | 3 |
| `reception.json` | `first_touch_keep_max_milli` | 150 | arbitrary, declared | 3 |
| `save.json` | `reaction_fast_ticks` | 3.0 | undocumented | 3 |
| `save.json` | `reaction_slow_ticks` | 6.0 | undocumented | 3 |
| `save.json` | `dive_speed_cm_per_tick` | 35.0 | undocumented | 3 |
| `save.json` | `dive_max_cm` | 220.0 | undocumented | 3 |
| `save.json` | `body_centre_cm` | 100.0 | explained, no source | 3 |
| `save.json` | `catch_speed_ref_cm_per_tick` | 250.0 | undocumented | 3 |
| `save.json` | `parry_rebound_milli` | 300 | arbitrary, declared | 3 |
| `save.json` | `tip_share_milli` | 750 | explained, no source | 3 |
| `save.json` | `standing_reach_share` | 0.75 | explained, no source | 3 |
| `save.json` | `reference_keeper_height_cm` | 190 | explained, no source | 3 |
| `scanning.json` | `scan_rate_min_per_s` | 0.2 | explained, no source | 3 |
| `scanning.json` | `scan_rate_max_per_s` | 0.8 | explained, no source | 3 |
| `scanning.json` | `scan_reach_cm` | 3000 | undocumented | 3 |
| `scanning.json` | `mark_radius_cm` | 800 | explained, no source | 3 |
| `scanning.json` | `weight_ball` | 100 | undocumented | 3 |
| `scanning.json` | `weight_opponent_on_ball` | 80 | undocumented | 3 |
| `scanning.json` | `weight_mark` | 60 | undocumented | 3 |
| `scanning.json` | `level_threshold_mrad` | 8 | sourced (derived) | 1 |
| `shot_choice.json` | `power_strong` | 0.85 | explained, no source | 3 |
| `shot_choice.json` | `power_placed` | 0.35 | explained, no source | 3 |
| `shot_choice.json` | `aim_edge_fraction` | 0.8 | explained, no source | 3 |
| `shot_choice.json` | `reading_weight` | 0.5 | explained, no source | 3 |
| `shot_choice.json` | `risk_weight` | 0.5 | explained, no source | 3 |
| `shot_choice.json` | `shot_range_cm` | 3500 | explained, no source | 3 |
| `shot_choice.json` | `progression_gain` | 1.5 | explained, no source | 3 |
| `shot_choice.json` | `progression_floor` | 0.4 | explained, no source | 3 |
| `shot_choice.json` | `pressure_radius_cm` | 300 | explained, no source | 3 |
| `shot_choice.json` | `kick_pressure_radius_cm` | 1500 | explained, no source | 3 |
| `shot_choice.json` | `carry_room_ref_cm` | 1000 | explained, no source | 3 |
| `shot_choice.json` | `clear_salience` | 2.5 | explained, no source | 3 |
| `shot_choice.json` | `clear_zone_cm` | 2500 | explained, no source | 3 |
| `shot_choice.json` | `loft_min_cm` | 1800 | explained, no source | 3 |
| `shot_choice.json` | `power_lob` | 0.2 | explained, no source | 3 |
| `stoppage_time.json` | `base` | 0 | undocumented | 3 |
| `stoppage_time.json` | `goal` | 60 | sourced | 1 |
| `stoppage_time.json` | `foul` | 20 | explained, no source | 3 |
| `stoppage_time.json` | `duel` | 0 | explained, no source | 3 |
| `thought.json` | `goal_width_cm` | 732 | sourced | 1 |
| `thought.json` | `possession_value` | 0.02 | sourced | 1 |
| `thought.json` | `forecast_step_cm` | 100 | sourced | 1 |
| `thought.json` | `believed_speed_cm_per_tick` | 65.0 | undocumented | 3 |
| `thought.json` | `believed_reaction_ticks` | 3.0 | undocumented | 3 |
| `thought.json` | `trust_ticks` | 10.0 | explained, no source | 3 |
| `thought.json` | `horizon_min_cm` | 1500.0 | sourced | 1 |
| `thought.json` | `horizon_max_cm` | 4500.0 | sourced | 1 |
| `profiles.json` | `roles.goalkeeper.height_cm` | [190, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.goalkeeper.weight_kg` | [85, 6] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.explosive_force` | [0.62, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.max_speed` | [0.35, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.injury_proneness` | [0.3, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.reactivity` | [0.7, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.finishing` | [0.1, 0.05] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.passing` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.first_touch` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.tackling` | [0.15, 0.08] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.goalkeeping` | [0.7, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.game_reading` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.decision_making` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.risk_management` | [0.4, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.vision` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.anticipation` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.creativity` | [0.2, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.concentration` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.work_rate` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.discipline` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.maximal_force` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.body_control` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.aggressiveness` | [0.4, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.emotional_control` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.heading` | [0.2, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.dribbling` | [0.15, 0.08] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.endurance` | [0.4, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.goalkeeper.characteristics.joint_mobility` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.height_cm` | [187, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.centre_back.weight_kg` | [82, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.centre_back.characteristics.explosive_force` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.max_speed` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.injury_proneness` | [0.3, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.reactivity` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.finishing` | [0.2, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.passing` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.first_touch` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.tackling` | [0.72, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.goalkeeping` | [0.05, 0.03] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.game_reading` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.decision_making` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.risk_management` | [0.35, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.vision` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.anticipation` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.creativity` | [0.3, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.concentration` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.work_rate` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.discipline` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.maximal_force` | [0.72, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.body_control` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.aggressiveness` | [0.62, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.emotional_control` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.heading` | [0.68, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.dribbling` | [0.3, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.endurance` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.centre_back.characteristics.joint_mobility` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.height_cm` | [176, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.full_back.weight_kg` | [72, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.full_back.characteristics.explosive_force` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.max_speed` | [0.7, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.injury_proneness` | [0.3, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.reactivity` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.finishing` | [0.3, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.passing` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.first_touch` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.tackling` | [0.62, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.goalkeeping` | [0.05, 0.03] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.game_reading` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.decision_making` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.risk_management` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.vision` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.anticipation` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.creativity` | [0.4, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.concentration` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.work_rate` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.discipline` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.maximal_force` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.body_control` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.aggressiveness` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.emotional_control` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.heading` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.dribbling` | [0.5, 0.13] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.endurance` | [0.62, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.full_back.characteristics.joint_mobility` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.height_cm` | [180, 6] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.central_midfielder.weight_kg` | [75, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.explosive_force` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.max_speed` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.injury_proneness` | [0.3, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.reactivity` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.finishing` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.passing` | [0.72, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.first_touch` | [0.7, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.tackling` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.goalkeeping` | [0.05, 0.03] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.game_reading` | [0.7, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.decision_making` | [0.68, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.risk_management` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.vision` | [0.65, 0.13] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.anticipation` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.creativity` | [0.6, 0.14] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.concentration` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.work_rate` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.discipline` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.maximal_force` | [0.58, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.body_control` | [0.62, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.aggressiveness` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.emotional_control` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.heading` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.dribbling` | [0.55, 0.13] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.endurance` | [0.66, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.central_midfielder.characteristics.joint_mobility` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.height_cm` | [174, 6] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.wide_midfielder.weight_kg` | [70, 5] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.explosive_force` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.max_speed` | [0.78, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.injury_proneness` | [0.3, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.reactivity` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.finishing` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.passing` | [0.62, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.first_touch` | [0.68, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.tackling` | [0.4, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.goalkeeping` | [0.05, 0.03] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.game_reading` | [0.58, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.decision_making` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.risk_management` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.vision` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.anticipation` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.creativity` | [0.55, 0.14] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.concentration` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.work_rate` | [0.6, 0.13] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.discipline` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.maximal_force` | [0.48, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.body_control` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.aggressiveness` | [0.42, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.emotional_control` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.heading` | [0.42, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.dribbling` | [0.68, 0.13] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.endurance` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.wide_midfielder.characteristics.joint_mobility` | [0.68, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.height_cm` | [182, 7] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.striker.weight_kg` | [78, 6] | covered by `roles` (undocumented); `_source`: orders of magnitude | 3 |
| `profiles.json` | `roles.striker.characteristics.explosive_force` | [0.7, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.max_speed` | [0.7, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.injury_proneness` | [0.3, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.reactivity` | [0.55, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.finishing` | [0.75, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.passing` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.first_touch` | [0.68, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.tackling` | [0.25, 0.1] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.goalkeeping` | [0.05, 0.03] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.game_reading` | [0.62, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.decision_making` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.risk_management` | [0.65, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.vision` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.anticipation` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.creativity` | [0.55, 0.14] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.concentration` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.work_rate` | [0.5, 0.13] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.discipline` | [0.45, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.maximal_force` | [0.62, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.body_control` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.aggressiveness` | [0.5, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.emotional_control` | [0.55, 0.15] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.heading` | [0.66, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.dribbling` | [0.62, 0.14] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.endurance` | [0.5, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
| `profiles.json` | `roles.striker.characteristics.joint_mobility` | [0.6, 0.12] | covered by `roles` (undocumented); generator prototype | 3 |
