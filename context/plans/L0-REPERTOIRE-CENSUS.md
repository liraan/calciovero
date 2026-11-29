# L0 — census of the technical repertoire (ADR-085, step 1)

**What this is.** The first step of ADR-085: for every row marked `to census`, ◐ or 👁 in the catalogue, say where it is in the code today and which already-declared root must command it. No new code, no `SIM_VERSION` +1: this document does not change football, it only says where it is. The roots are those of `L0-match/design/ACTIONS.md` (which uses `foot` and `risk` as shorthands for `left foot`/`right foot` and `risk management`, and `→ jump` for the jump, which is not a root but a branch of explosive force, height and joint mobility).

**States.** **present** = the gesture exists and is commanded by roots; **partial** = part of the gesture exists, but the finger or the execution is missing; **absent** = no branch in the code; **invisible** = it exists in the engine and in the event, but no observer (narration, 2.5D) shows it.

**LUNA filter.** Every row inherits from ADR-085 the finger that changes and the moon that stays: the catalogue is of the population, each player sees and executes a subset according to his own roots.

Static census of the source: proof that the code exists, not how often the gesture happens in a match. Frequency is measured afterwards, with 42..101.

## 3. Reception and first control

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Foot control (inside, outside, sole) | `ds-orchestrator/src/lib.rs:692 resolve_reception`; `ds-match/src/state.rs:91 FEET_BAND_CM` | partial | first touch, foot, body control | The difficulty of the first control is generic; the foot as a finger is not modelled. |
| Chest control | `ds-orchestrator/src/lib.rs:692 resolve_reception`; `ds-match/src/state.rs:91 FEET_BAND_CM` | absent | first touch, body control | The chest appears only in a comment in the band under 1 m; no branch. |
| Thigh or knee control | `ds-orchestrator/src/lib.rs:692 resolve_reception`, `:874 control_spill`; `ds-match/src/state.rs:91 FEET_BAND_CM` | absent | first touch, body control | No thigh/knee model; the spill is agnostic to the finger. |
| Head control | `ds-match/src/plugins/technique.rs:207 meet_ball_in_air`, `:49 aerial_contenders`, `:114 header_at_goal`, `:319 tell_pass_met_in_air` | partial | first touch, heading, body control | Head and duels exist; controlled head reception is missing (the high ball is completed, shot or cleared away). |
| First-time control | `ds-orchestrator/src/actor.rs:169 first_time`; `ds-match/src/plugins/technique.rs:544 plays_first_time` | partial | first touch, game reading, passing, decision making | Only control vs clearance is decided; the first-time shot and pass are explicitly future work (OI-100). |
| Control on the run, damping (OI-123) | `ds-match/src/plugins/technique.rs:687 receives_loose`; `ds-match/src/spatial.rs:1369 follow_carrier`; `ds-orchestrator/src/lib.rs:874 control_spill` | partial | first touch, dribbling, acceleration | Loose-ball control and spill in movement exist; the model of the damping step is missing. |
| Receiving while turning | `ds-orchestrator/src/actor.rs:169 first_time`; `ds-match/src/spatial.rs:1369 follow_carrier` | absent | first touch, body control, joint mobility | No reception branch with body rotation. |
| Ground reception, trapping | `ds-orchestrator/src/lib.rs:692 resolve_reception`, `:874 control_spill`; `ds-match/src/plugins/technique.rs:851 control_loose_ball` | partial | first touch | Ground control kills velocity with `first touch`; the sole's detail is missing. |
| Flick away, deflection | `ds-match/src/plugins/technique.rs:544 plays_first_time`, `:687 receives_loose`, `:1003 deflects_the_pass` | partial | first touch, passing | Clearance and deflection exist, not as an intentional pass with one touch. |
| Turnover reception | no `turnover` symbol; nearest `ds-match/src/plugins/technique.rs:687 receives_loose`, `:851 control_loose_ball`, `:1003 deflects_the_pass` | absent | first touch, game reading, reactivity | Loose balls after contacts and interceptions are handled generically. |

## 4. Passing and build-up

| Gesture | Where it is | State | root | Note |
|---|---|---|---|---|
| Short pass | `ds-orchestrator/src/read.rs:1427 ChoiceKind::Pass`; `ds-orchestrator/src/lib.rs:586 resolve_pass` | present | passing, foot, vision, game reading, risk | Choice, weight, accuracy and imagination of the reception. |
| Long pass, switch of play | `ds-orchestrator/src/lib.rs:586 resolve_pass`, lofted branch | present | passing, foot, explosive force, game reading | The long pass is the high pass. |
| **Through ball into space** | `ds-orchestrator/src/read.rs:1528 through_candidates` → `:1582 ChoiceKind::Through`; `choice.rs:34-39` and `:181-193` (visibility from `creativity`); `ds-match/src/plugins/thought.rs:221-224`, `:473`; `ds-match/src/fact.rs:120-122`; `ds-match/src/state.rs:185-186`, `:318-319` | **invisible → visible in SIM 168** | game reading, vision, passing, decision making, risk | Generated since SIM 79, qualifier `through: true` in the event. Before the change `ds-narrative/src/lib.rs:142-147 pass_verb` checked only `cross`; `tools/ds-gui/src/app.rs:1353-1434 gestures` did not read `through`; `tools/ds-gui/src/animation.rs:43` sent every `Pass` to `KickOrHeader`. The only observer naming it was `ds-match/tests/repertoire.rs:89,160`. Now narrator and 2.5D read the qualifier; the choice is intact. |
| **Backheel** | no `heel`/`backheel` symbol | absent | passing, first touch, body control, game reading | No choice, no event, no test. |
| Outside-of-the-foot pass, curl | `ds-match/src/spatial.rs:781 natural_foot_at`; `ds-orchestrator/src/lib.rs:586 resolve_pass` (foot/error/drift `:604-650`) | absent | passing, foot, body control | The outside of the foot is only the choice of foot relative to the side of the ball; no curl. |
| Trapped, ground pass | `ds-orchestrator/src/read.rs:1427 ChoiceKind::Pass`; `ds-orchestrator/src/lib.rs:586 resolve_pass`, non-lofted branch `:678-680` | partial | passing, foot | Generic ground pass exists; the trapped gesture and its qualifier are missing. |
| Wall pass, one-two | no one-two/give-and-go symbol; nearest `ds-orchestrator/src/read.rs:1427`, `:1528` | absent | passing, game reading, decision making | There is no return state: the passer chooses only a receiver or an arrival point. |
| Third-man pass | `ds-match/src/plugins/thought.rs:202-211 scene.runs`; `ds-orchestrator/src/read.rs:1528 through_candidates` | absent | passing, game reading, vision | Forward runs are visible to the through-ball builder; the third-man chain is missing. |
| **Header through ball from a high ball** | `ds-match/src/plugins/technique.rs:207 meet_ball_in_air`, `:319 tell_pass_met_in_air`, `:114 header_at_goal` | absent | heading, first touch, game reading, vision | A high pass can be won in the air and marked completed, but there is no header pass/flick event or gesture. |
| Chest, shoulder pass | `ds-orchestrator/src/lib.rs:586 resolve_pass`; `ds-match/src/fact.rs:54 TrajectoryKind::Pass` | absent | first touch, passing, body control | The pass trajectory is only foot/hands (`foot`, `throw`). |
| Goalkeeper distribution: roll | `ds-match/src/plugins/keeper.rs:71-74 in_hands`; `ds-match/src/plugins/thought.rs:409-420` (throw/kick); `ds-match/src/plugins/set_pieces.rs:229 GoalKick taker` | absent | passing, foot, vision, game reading | Throws from the hands and the clearance pass exist; placing on the ground and rolling are missing. |

### The through-ball chain, in full

1. `read.rs:1528-1586` builds the candidates and pushes `ChoiceKind::Through { to, at }` (`:1582`).
2. `choice.rs:181-193` modulates the visibility of `Through`/`Loft` with `creativity`: it is the individual repertoire filter, already implemented.
3. `thought.rs:221-224` translates the choice into `ChosenAction::Pass { at: Some(at) }`; `:473` preserves `through: at.is_some()`.
4. `fact.rs:120-122` emits `EventType::Pass` with `{ "complete": ..., "through": true, "cross": ... }`; `state.rs:185-186` and `:318-319` carry it.
5. Until SIM 167 no observer named it: the gesture was there, the watchers could not see it. From SIM 168 `pass_verb` says "threads it through", importance is `Medium` (the comment shows it even without "every touch"), and `gestures` in 2.5D assigns the new `scene::Gesture::Through` from the event qualifier alone.

The first concrete intervention is done: the through ball is visible without changing the player's choice. What remains is the measure on 42..101 and the maintainer's visual judgement.

## 5. Dribbling and beating the man

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Head-up carry | `ds-calculator/src/movement.rs::touch_period_ticks:139`; `ds-match/src/spatial.rs:1799` | present | dribbling, run, vision | The carrier's stride is scaled by dribbling. |
| Take-on, beat in the run | `ds-match/src/plugins/duels.rs:125,140 beaten_by_dribble`; `ds-orchestrator/src/lib.rs:231-238 resolve_duel`; `ds-calculator/src/duel.rs:230-238 answer_force` | present | dribbling, explosive force, body control | **What the engine calls `dribble`: duel outcome**, not a gesture; the event has only `{ "past": slot }`. |
| **Double step (feint, scissor)** | `ds-match/src/plugins/duels.rs:140 beaten_by_dribble` | absent | dribbling, body control, explosive force | No feint: the only way to beat the man is the generic `TakeOn`. |
| Shoulder, step feint | `ds-orchestrator/src/choice.rs:26 ChoiceKind` | absent | body control, dribbling, game reading | No feint variant. |
| Roulette, turning on himself | `ds-orchestrator/src/choice.rs:26 ChoiceKind`; `ds-calculator/src/movement.rs` (joint mobility → rotation speed) | absent | dribbling, body control, joint mobility | Joint mobility commands turn speed, not a gesture. |
| Cruyff turn, drag-back | `ds-orchestrator/src/read.rs:972 shift_candidate` | absent | dribbling, first touch, body control | `Shift` is a touch on the strong foot, not a dragging back. |
| Nutmeg, ball through the legs | `ds-match/src/plugins/duels.rs:140 beaten_by_dribble` | absent | dribbling, first touch, vision | No pass between the legs. |
| **Aerial control + beat** | `ds-match/src/plugins/technique.rs:207 meet_ball_in_air`, `:245 Duel{aerial:true}` | partial | first touch, body control, dribbling, heading | Aerial duel and bringing the ball down to the feet exist; the beat after the control is missing. |
| Change of pace | `ds-calculator/src/movement.rs::touch_period_ticks:139`; `ds-match/src/spatial.rs:1799` | partial | dribbling, explosive force | Acceleration and the carrier's stride exist; no accelerating after the feint. |
| Protecting the ball | `ds-calculator/src/duel.rs:220-228 answer_force` (`Shield`) | present | maximal force, body control, first touch | `tests/repertoire.rs:62` lists it in `NOT_YET` as a visible movement, not as a choice. |
| Turning with the ball | `ds-match/tests/repertoire.rs:41 NOT_YET ("turn")` | partial | dribbling, body control, joint mobility | Turn speed exists but the direction changes instantaneously and is not visible. |

Dribbling today, in full: the carrier chooses `CarrierAnswer::TakeOn` or `Shield` in `resolve_duel`; if he wins with `TakeOn`, `beaten_by_dribble` puts the defender in `OffBallAct::Hold` and emits `EventType::Dribble { past }`. There is no choice on **how** the man was beaten: that is why all the feint/pace/turn rows are absent, not hidden.

## 6. Shooting and finishing

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Foot shot | `ds-orchestrator/src/lib.rs:440 resolve_shot`; `ds-orchestrator/src/outcome.rs:42 ShotType` | present | finishing, foot, explosive force, composure | `finishing` is the document's name, `shooting` the latent in the code. |
| **First-time shot** | `ds-match/src/plugins/technique.rs:544 plays_first_time`; `ds-orchestrator/src/actor.rs:161` | absent | first touch, finishing, game reading | Only the first-time clearance exists: the first-time shot was SIM 166, tried and removed (OI-100). |
| Weak-foot shot | `ds-match/src/spatial.rs:781 natural_foot_at`; `ds-orchestrator/src/lib.rs:604-650` | present | finishing, foot | The foot modulates error and drift. |
| Volley | `ds-orchestrator/src/context.rs:68 ShotContext.contact_height` | absent | finishing, first touch, body control | `contact_height` is only the low/high contact of a ground shot; the ball in the air is headed or brought to the feet. |
| Half-volley | `ds-match/src/plugins/keeper.rs:80`; `ds-calculator/src/obstacle.rs:55` | absent | finishing, first touch, body control | Bounces are physics; there is no second contact with a shot choice. |
| Header at goal | `ds-match/src/plugins/technique.rs:114 header_at_goal`; `tools/ds-gui/src/animation.rs:44` | present | heading, → jump, game reading | `ShotType::Header`, visible. |
| Diving header | `ds-match/src/plugins/technique.rs:114 header_at_goal` | partial | heading, → jump, body control, courage | The header is there, the body does not dive: the `Diving` pose is only the goalkeeper's. |
| Overhead kick, bicycle | `ds-orchestrator/src/outcome.rs:42 ShotType` | absent | finishing, body control, explosive force, courage | Every foot shot is struck by a carrier on the ground. |
| Chip over the goalkeeper | `ds-orchestrator/src/lib.rs:440 resolve_shot`, `ShotType::Lob` | present | finishing, passing, game reading | Only as a lob, visible. |
| Curved shot around the wall | `ds-orchestrator/src/outcome.rs:42 ShotType` | absent | finishing, foot, body control | No curve or spin in the shot; free kicks do not go around the wall. |
| Follow-up of a rebound | `ds-match/src/plugins/keeper.rs:80`; `ds-calculator/src/obstacle.rs:55` | absent | finishing, reactivity, game reading | Rebounds are physics; there is no decision on the second ball. |
| Penalty, free kick | `ds-orchestrator/src/lib.rs:586 resolve_pass`; `ds-match/src/plugins/set_pieces.rs` | present | finishing, set pieces, foot | But see the warning on `set pieces` at the bottom. |

No gesture in this family is present-but-invisible: everything the engine produces is already covered by `tests/repertoire.rs`. The two invisible acts the test tracks, `turn` and `shield` (`NOT_YET:41,62`), have been included in families 5 and 1.

## 1. The body (everyone)

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Walk, run, sprint | `ds-match/src/spatial.rs:1560 move_agents`; `ds-orchestrator/src/lib.rs:1027 resolve_movement` | present | max speed, explosive force, weight; fatigue | — |
| Accelerate, restart | `ds-calculator/src/movement.rs` | present | explosive force, acceleration | — |
| Brake, stop | `ds-calculator/src/movement.rs` | present | body control | — |
| Turn, change direction, pivot | `ds-calculator/src/movement.rs`; `ds-match/tests/repertoire.rs:41 NOT_YET ("turn")` | partial / invisible | joint mobility, body control, weight | Direction changes instantaneously; no visible frame. |
| **Jump, land** | `ds-match/src/spatial.rs:1560 move_agents`; `ds-orchestrator/src/lib.rs:507 aerial_reach_cm`, `:1027`; `ds-match/src/record.rs:37-47 AgentFrame` | partial / invisible | explosive force, height, joint mobility | The jump is a static aerial-reach bonus; no jump or landing event, no vertical field in the frame. |
| Dive, fall, get up (off the field) | `ds-match/src/plugins/duels.rs:95-99,140-157`; `ds-calculator/src/duel.rs:66-67 slide_recovery_ticks` | absent as a gesture | body control, courage | The missed tackle only lengthens the cooldown (`down`); no dive or event. |
| Last the 90 minutes | `ds-orchestrator/src/lib.rs:1107-1140 resolve_latency`; `ds-db/src/latents.rs` | present | endurance | — |
| Goalkeeper's dive (comparison) | `ds-calculator/src/save.rs:60-71 reach_cm`, `:115-122` (twins); `ds-match/src/plugins/keeper.rs:24-140` | present-but-invisible | reactivity, explosive force, → jump, handling | Reach changes with the roots, but `Save` has only `{x,y,z,held}`; "getting set" is in `NOT_YET:54-56`. |

## 2. The eyes and the mind

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Look around, scan | `ds-orchestrator/src/read.rs` (visual cone) | present | vision, game reading | — |
| Read the game, anticipate | `ds-orchestrator/src/read.rs` | present | game reading | — |
| Decide | `ds-orchestrator/src/lib.rs:1107-1140 resolve_latency` | present | decision making, concentration, crowding, fatigue | — |
| Manage risk | `ds-orchestrator/src/choice.rs` | present | risk | — |
| **Concentrate, get distracted** | `ds-orchestrator/src/lib.rs:1135-1136 resolve_latency`; `ds-db/src/latents.rs:161-163` | partial / invisible | concentration | Only multiplies latency; no distraction event, no trace in the record. |
| Communicate (shout, gesture) | `ds-match/src/plugins/bench.rs:417-480` (coach→team only via `Instruction`); `ds-model/src/squad.rs:120` | absent (player→player) | **no declared root** | The ADR puts "—": before adding the gesture a decision is needed, not an invented number. |

## 7. Defend, clear, stop

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Foot, head clearance | `ds-match/src/plugins/technique.rs` | present | passing, explosive force, heading | — |
| **Goal-line save** | `ds-match/src/plugins/technique.rs:411 block_shot`; `ds-match/src/plugins/ball.rs:208 check_goal_line`; `ds-match/src/plugins/keeper.rs:76-137` | absent | reactivity, body control, courage | Clearance exists, not the body on the line; `block_shot` applies only under `off.block_height_cm`. |
| Interception | `ds-orchestrator/src/offball.rs:156-190 defend` | present | game reading, reactivity, sprint | — |
| Block shot or pass | `ds-match/src/plugins/technique.rs:411 block_shot` | present | reactivity, first touch, courage | — |
| Standing tackle, jockey | `ds-orchestrator/src/offball.rs:156-190 defend`; `ds-calculator/src/duel.rs` | present | tackling, body control, discipline | — |
| Sliding tackle | `ds-calculator/src/duel.rs:66-67 slide_recovery_ticks`; `ds-match/src/plugins/duels.rs:95-99` | present | tackling, explosive force, body control | The cost is a cooldown, not a visible movement. |
| Catch, parry | `ds-orchestrator/src/outcome.rs:82-89 SaveOutcome`; `ds-match/src/plugins/keeper.rs:60-139` | present | handling, body control | — |
| **Goalkeeper spill** | `ds-calculator/src/control.rs:11-13 spill_speed`; `ds-orchestrator/src/lib.rs:872-877 control_spill`; `ds-match/src/plugins/technique.rs:1044-1062`; `tests/repertoire.rs:58-60 NOT_YET` | absent for the goalkeeper | handling, body control | Spill exists only as an outfield player's first control, and reads *first touch*. |
| **Punch** | `ds-match/src/plugins/keeper.rs:60-139`; `ds-orchestrator/src/lib.rs:730-749 resolve_save` | absent | handling, explosive force | `tipped` is a deflection onto the crossbar, not a chosen punch. |
| Goalkeeper position | `ds-match/src/spatial.rs:1600-1634 move_agents`; `ds-calculator/src/keeper.rs:16-18 line_depth_cm`; `ds-match/src/balance.rs:199 KeeperBalance` | partial | game reading, concentration | The view uses `foreshight(gk)`. |
| Get set | `ds-orchestrator/src/lib.rs:1107-1140 resolve_latency`; `tests/repertoire.rs:54-56 NOT_YET` | absent | reactivity, concentration | It is folded into reaction time; no pose. |
| Come out, come out on a cross | `ds-orchestrator/src/offball.rs:84-93 Place`, `:156-163 may_leave`, `:212-219 Challenge`; `ds-match/src/plugins/thought.rs:689-711 keeper_first` | partial / invisible | decision making, courage, → jump, handling | He comes out only for a ball he thinks he can take first; no dedicated event. |

## 8. Aerial play

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| **Aerial duel, timed jump** | `ds-match/src/plugins/technique.rs:49-111 aerial_contenders`, `:207-313 meet_ball_in_air`; `ds-orchestrator/src/lib.rs:507-542 aerial_reach_cm`; `ds-calculator/src/duel.rs:268-279 aerial_force`; `ds-match/src/plugins/thought.rs:672-688` | partial: duel yes, timing no | heading, → jump, maximal force, height, game reading, courage | The winner is the argmax of static `aerial_force`; courage decides only whether to go. No timing choice. |
| Contested header | `ds-match/src/plugins/technique.rs:269-312` | present | heading, → jump, game reading | Three branches: at goal, away, down to the feet. |
| **Header flick, high deflection** | `ds-match/src/plugins/technique.rs:269-312` | absent | heading, first touch, game reading | No choice of deflection direction nor back-of-the-head contact. |
| Contest on throw-in, corner, free kick | `ds-match/src/plugins/technique.rs:207-313`; `ds-match/src/plugins/set_pieces.rs:30-58,77-137,270-361`; `ds-match/src/plugins/thought.rs:662-725` | present-but-invisible | heading, → jump, game reading | Generic contest also applies after restarts; `Duel` carries only `aerial:true`, without restart context. |

## 9. Off the ball (the read that moves)

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Hold the position | `ds-orchestrator/src/offball.rs` | present | game reading, discipline | — |
| Press | `ds-orchestrator/src/offball.rs:156-190 defend`; `ds-match/src/fact.rs:35-47 RelationEnterExit` | partial / visible as `Pressure` | aggressiveness, work rate, game reading, sprint | Salience is read; a quantity of intensity/duration is missing. |
| Cover, track back, close in | `ds-orchestrator/src/offball.rs` | present | game reading, work rate, run | — |
| Mark, follow the man | `ds-orchestrator/src/offball.rs:192-198,318-322`; `ds-match/src/plugins/thought.rs:781-810 to_mark` | present-but-invisible | game reading, concentration, discipline, sprint | Off-ball act that moves the player; no event or frame field. |
| Offer for the pass | `ds-orchestrator/src/offball.rs` | present | game reading, decision making | — |
| Attack depth | `ds-orchestrator/src/offball.rs:24-27,337-348 OffBallAct::Run` | present | game reading, sprint | — |
| Check back, come back onto the strong foot | `ds-orchestrator/src/choice.rs:70-74 ChoiceKind::Shift`; `ds-match/src/plugins/thought.rs:324-349` | absent as a gesture | game reading, decision making | `Shift` is a touch on the strong foot and a step towards the centre, not the body returning towards the ball. |
| Combine, third man running | `ds-orchestrator/src/choice.rs:32-39 ChoiceKind::Through`; `ds-match/src/plugins/thought.rs:202-211 scene.runs` | partial: ingredients | passing, game reading, vision | The through ball for a running teammate is there; no one-two/third-man chain choice. |
| Offside, hold the line | `ds-match/src/plugins/rules` | present | game reading, discipline | — |

## 10. Restarts

| Gesture | Where it is | State | Root | Note |
|---|---|---|---|---|
| Kick-off, throw-in, goal kick, corner | `ds-match/src/plugins/set_pieces.rs:201-263 restart_taker` | present | role, passing, set pieces | — |
| **Long, short throw-in** | `ds-match/src/plugins/set_pieces.rs:231-243`; `ds-match/src/plugins/thought.rs:411-431`; `ds-orchestrator/src/lib.rs:586-650`; `ds-calculator/src/kick.rs:28-31` | absent as a choice | passing, foot | Distance is only that of the chosen receiver; only the goalkeeper's throw has a dedicated limit. |
| **Near, far corner** | `ds-orchestrator/src/lib.rs:619-650 resolve_pass`; `ds-match/src/plugins/technique.rs:33-43 compute_cross`; `ds-match/src/fact.rs:52-62 TrajectoryKind` | absent | passing, foot, body control | No curve/spin: pass drift is contact error, not a curled cross. |
| Free kick, penalty | `ds-orchestrator/src/lib.rs:586 resolve_pass`; `ds-match/src/plugins/set_pieces.rs` | present | finishing, set pieces, foot | — |
| Set-piece routines (L1) | `ds-match/src/plugins/set_pieces.rs:451-557 form_wall/release_wall`, `:270-361 clear_the_spot`, `:201-263` | partial: defensive wall only | game reading, passing, vision | The wall reads goalkeeper reach, goal, distance, body; no attacking routine. |

## The goalkeeper does not change identity

Explicit check requested by ADR-084:

- `Place` is `Outfield | Keeper { ball_in_area }` (`ds-orchestrator/src/offball.rs:84-93`), built in `ds-match/src/plugins/thought.rs:789-797` from `keeper_id = squad.players.first()` (`:648`). It is a **fact of the scene**: it gates `may_leave`, excludes press/mark/cover/intercept and chooses the challenge.
- `in_hands: Option<PlayerId>` is a **ball state** (`ds-match/src/state.rs:299-301`), set on a held save (`keeper.rs:71-74`) or a high catch (`technique.rs:269-279`), removed when he plays the ball (`thought.rs:271`).
- With the ball the goalkeeper goes through the same `Actor::decide` / `ChoiceKind` as everyone (`thought.rs:212-241`). The only exception: a short non-lofted pass becomes a throw (`thought.rs:409-414`; `lib.rs:596-623`; `kick.rs:28-31`).
- **Verdict:** he does not change identity. Same latents, same choice; `Place::Keeper` is a reading of the scene and `in_hands` is possession. In the code the field is called `goalkeeping`, in the catalogue `handling`.

## Warnings that emerged from the census

1. **`set pieces` is not a declared root** in the current model: the prototype composite was removed (`ds-db/src/latents.rs:31`), although `ACTIONS.md` still uses it. Do not add an invented root: it must be decided separately before writing gestures that use it.
2. **Communicating has no declared root** ("—" row in ADR-085): today only coach→team exists. Adding the player→player gesture requires a decision, not a new number.
3. **`finishing` in the catalogue is `shooting` in the code**, `foot` is `left/right foot`, `→ jump` is a branch of explosive force + height + joint mobility: they are different names of the same root, not new roots.
4. The census is static: it says where the code exists, not how often the gesture happens. Frequency is measured on 42..101 after every intervention.
