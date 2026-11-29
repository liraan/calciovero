# On-pitch behaviours (draft, to propose to the maintainer)

Behaviours before statistics (maintainer, 17 November 2026): statistics say *how much*, behaviours say *what*. Tuning numbers on players doing the wrong things gives a match that balances the books and looks like Subbuteo. This catalogue says what a footballer does on the pitch; calibration comes afterwards, on top of right behaviours. Passed through the real-match and LUNA filters.

## The principle: tendencies, not scripts

We do not reason by problems, we reason by **tendencies**: the inclinations a footballer has during the match. They are not scripts: the engine never commands a player (`VISION.md`; ADR-043, the choice belongs to the actor). A tendency is what each player's thinking arrives at on its own, from his perception (ADR-062: he sees what he looked at, not the truth) and from his characteristics. LUNA: no dice, no bonus; a tendency is a cause in thinking.

Tendencies come from **two sources**, and the difference matters:

| Source | What it decides | Where its strength comes from | Can it change |
|---|---|---|---|
| **The footballer** | general behaviour: how he is on the pitch, in every team | his characteristics, especially the cognitive family (game reading, decision, vision, concentration), which grows with experience, i.e. with matches played (decision AS) | no: it is him |
| **The tactics** | the team's behaviour: where, when, in which shape | the coach's board (decision AL): the drawings, the responsibilities, the choices | yes: the board, before and during the match |

**How they combine.** Tactics say where to stand and what to do in that phase; the footballer does it with his tendencies. Discipline decides how much he sticks to tactics when the tendency pushes elsewhere; game reading decides how well he chooses the moment; the body decides how well he does it (`L0-match/design/CHARACTERISTICS-AND-ABILITIES.md` §6, the role's two filters). An experienced, disciplined player does the right thing in the right place; a young one does it late, an undisciplined one does it where he wants.

**The backbone** is the classic principles of play, those taught in coaching courses (in attack: penetration, support, width, mobility, improvisation; in defence: delaying, covering, balancing, squeezing, controlling), read for the individual player.

## The layers (maintainer, 17 November 2026)

The catalogue is built from the base, in the order in which football is learned:

1. **How to play the ball:** the purpose of the game and its measure (written below, approved).
2. **Positioning and each role's responsibilities:** who occupies which space and why, with and without the ball (written below, approved).
3. **The paired units:** the two centre-backs, the full-back and the winger, the two strikers, the goalkeeper and the centre-backs, the midfield pair; understanding arises from successful plays together (decision BB) (written below, approved).
4. **The tactics:** the coach's board, already decided (decisions AL, AG, AO, AP in `L1-COACH.md`); part 2 below gives its summary for behaviours.

Part 1's player tendencies are redistributed into layers 1 and 2 as they are written.

### Modern football is part of the game (maintainer, 20 November 2026)

The maintainer: "we must put modern football's concepts into behaviours, simply because it encodes what happens on the pitch". It is not a new module to teach the engine: it is the same grammar read at higher resolution. Every entry below is an observable tendency — perception plus characteristics — not a script; the coach's board (layer 4) can assign it, not implant it. No new number, no dice.

| Modern concept | What is seen on the pitch | Where it already lives in the catalogue |
|---|---|---|
| **Occupation of space, role as function** | the full-back comes inside, the centre-forward comes towards the ball: they remain the full-back and the centre-forward | layer 2, "The language of space" and "The basic roles" |
| **Building from the back** | goalkeeper and centre-backs offer, there is always a passing line, the opponents' first line is broken | layer 2 (goalkeeper, centre-back); layer 3 (goalkeeper and centre-backs) |
| **Inverted full-back, centre-back widening, false nine** | whoever occupies the corridor changes, the function stays; the striker drops and holds the defender | board variants (decision AL) in "The basic roles" |
| **High pressing and counter-pressing** | right after losing, who counter-presses and who covers the depth | layer 1 (phases), layer 2 ("In transitions" column) |
| **Preventive defence, high line and offside** | how many stay behind the ball (usually three plus two), the line steps up and the goalkeeper covers behind | "Where they come from", layer 3 (goalkeeper and centre-backs); the choice is layer 4 |
| **Rotations and triangles** | if one moves, another occupies his space; you escape pressure together | layer 3, "The units of modern football" |
| **Calls and understanding on the pitch** | "leave it!", "I'll go!", "man!": whoever hears them follows them as far as he trusts | layer 3, "How it works in the engine" |
| **Fast transitions** | as soon as you win or lose it, the first choice is forward, not reorganising | layer 2, "In transitions" column |

This table encodes **what happens**, it does not declare that the engine already executes it:
where the cognitive chain is not there yet, this page's test table marks the entry as to be verified.

### Instinct: common presence, personal quality (maintainer, 20 November 2026)

The maintainer: "we must make certain concepts *instinctive* for players on the pitch, not all of them depending on their characteristics of course". The concept is neither a module nor a script: it is a term of salience present in every player even when the characteristic is minimal. The characteristic does not decide *whether* the act exists, but *how well and how early* it is performed.

| Axis | What it decides | Where it is |
|---|---|---|
| **Presence — the instinct** | every player knows a loose ball is to be taken, that in front of his own goal you clear or mark, that the nearest presses and the second covers, that in the box you stand between man and goal, that after losing you counter-press or drop back | common grammar of the game (ADR-052 + Laws): constant term of salience |
| **Quality — the characteristics** | how well and how early he does it: reading, reactivity, technique, body, courage | the latents already in `ds-db` |
| **Assignment — role and tactics** | *who* does it in that phase: preventive defence, width, depth, inverted full-back, false nine, sweeping goalkeeper | layers 2 and 4 of the catalogue |

**The rule in code.** Where an instinct meets a characteristic, the term has the form `base + gain × characteristic`, not the product alone: even the worst acts, the best acts better. The rule is named `instinct(base, gain, characteristic)` in `ds-orchestrator/src/offball.rs:389`, with the twin proving it; the challenge is `challenge_salience × (0.5 + 0.5 × tackling)` (line 311), marking has the same base on reading (line 320), and offering and the run behind the line are space value × run, without dice. Presence, then, is guaranteed *before* the characteristic: the nearest goes to the loose ball at any distance (`goes_for_loose_ball(0, reading, _)` is `true` even with `reading = 0.0`), and the first defender presses and marks with weight 1 (`rank(0) = 1.0`). The twins proving it are `the_nearest_goes_for_a_loose_ball_at_any_distance` and `in_reach_he_challenges`.

**What remains a read, not an instinct.** The terms still pure products are those of the *second* man (`rank(1) = reading × second reader`, lines 164-168 and 245-249): deciding whether to double up, or whether two go on the same ball, is a choice of whoever reads the scene better, not a reflex. Making it instinctive would make two players run on every ball, leave spaces uncovered and contradict the ADR-051 twin. Understanding (layer 3) is also an assignment factor: whoever knows the teammate yields, whoever does not may go. The distinction must be kept: instinct = the first always acts, reading = the second chooses whether to join.

### One rule, one function (maintainer, 20 November 2026)

The maintainer: "let every crate have one function", "so they are not redundant and do not create contradictory rules that change players' behaviour on the pitch". The criterion is LUNA: if the same rule is written twice, the same player reads the scene with one number and executes with another. Every formula therefore lives in the crate that owns it, and the others call it:

| Rule | Single function | Who calls it |
|---|---|---|
| sliding reach | `DuelBalance::slide_reach_cm` (`ds-calculator`) | reception scene (`ds-orchestrator`), duels and reception (`ds-match`) |
| goalkeeper's standing reach | `SaveBalance::standing_reach_cm` (`ds-calculator`) | imagined shot, save, wall (`ds-calculator`, `ds-match`) |
| top-speed interpolation | `GroundTruth::top_speed_base` (`ds-orchestrator`) | movement, reading from the bench, off-ball races |

### The house of measures (maintainer, 21 November 2026)

The shared measures with which a player evaluates the options he perceives have one house only: `ds-orchestrator/src/behaviour.rs` (`behaviour`). One responsibility — saying how much a perceived option is worth — in one crate, the one that already owns the decision (ADR-041 §1, ADR-043). Whoever chooses the act remains the actor; whoever applies the effect remains the engine. The functions `soon`, `space_value`, `place_weight`, `instinct`, `obey` and `goes_for_loose_ball` live there once only and the other modules call them: two copies of the same measure would make the scene read with one number and acted on with another.

Inside `behaviour.rs` there are two entries of the same measure, not two responsibilities (maintainer, 21 November 2026):

- **Basic notions (instinct, always present in L0):** `instinct`, `goes_for_loose_ball`, `soon`, `space_value`. Every professional knows them even with the minimum characteristic: the characteristic changes how well and how early he acts, not whether the act exists (§55-81).
- **Activatable notions (tactics, L1):** `place_weight` and `obey`. They teach the player nothing: they change how much, in this match, something he already knows counts. They arrive at runtime as the coach's intention (`ds_model::Intention`: shape, block height, width) and as a requested act (`OffBallScene::asked`); discipline says how much the player follows the plan instead of his own reading. Never a weight on the option nor a characteristic (ADR-059:41, :58).

Both notions **always defer to the player's reading of the pitch**: they only weight options he perceives (ADR-043, ADR-062); what he does not see does not exist for his measure. The coach's intention does not replace the reading — discipline says how much he follows the plan *instead of* his own reading, not how much less the reading is worth (ADR-059:41-42).

This is not a new module teaching football to the engine (§31-38): it is the same grammar with a declared house. The catalogue remains for us; players read the functions, not the document. Moving a function does not change a tick: no new number, no dice, no SIM bump.

In the same spirit, at L0 there is no random component, not even unused (maintainer, 20 November 2026): the RNG module and `rand` dependencies are removed. The player chooses with his reading of the scene and his characteristics; a datum the model cannot explain is not covered with a drawn number (ADR-035).

Fatigue remains an explicit multiplier of whoever has already run: the off-ball race uses the pace the player *believes* he has, movement and the bench what he actually has, but the starting interpolation is one. The twins `reach_has_one_value` and `the_pace_that_moves_and_the_pace_that_is_read_are_one_number` block the old values: the unification is arithmetically identical (goldens intact, no new `SIM_VERSION`). What is not unified are different quantities with the same name, like the two `mark_radius_cm` (300 cm for offering, 800 cm for looking): they are two situations, not one badly written rule.

## Layer 1 · How to play the ball (approved by the maintainer)

The base already exists in the doctrine: it is ADR-052 (every player thinks), with its 14 November note (the first objective is the ball). Here it is said as a footballer lives it.

1. **The purpose:** score more goals than the opponent in the match's time, within the rules. Hence the game's only measure (ADR-052 §3): everything a player does is worth how much it brings his team closer to the goal and how much it moves them away from conceding.
2. **You play with three resources:** the ball (whoever has it decides), space (where you can play), time (how much you have before pressure). Every gesture trades one for another: a sideways pass buys time, a dribble risks the ball for space.
3. **The first objective is having the ball** (maintainer, 14 November): a loose ball is worth more than any place in the formation. But it is a means, not the end: you keep it until you cannot advance, and if you lose it, better far from your own goal.
4. **The game has a direction, forward:** a position's value grows towards the opponents' goal; possession that does not advance is worth only as safety.
5. **You play in eleven:** each decides for himself, but the measure is the team's; nobody keeps the ball for himself nor runs for himself.
6. **The opponent plays the same game:** that is why you read what he is about to do, and anticipate.
7. **The game has phases,** which the player recognises from what he sees, not states the engine switches: with the ball, without the ball, the two transitions, dead balls.

**What this means for the engine, and why today it looks like Subbuteo.** ADR-052 §5 says even off-ball acts (pressing, covering, making oneself available, offering, marking) are chosen with the same measure. Today whoever has the ball thinks; the other twenty are put in their place by a geometric formula (`shape.rs`: the line 30 m behind the ball, never under 10 m from the goal, attackers at the top of the block). One player out of twenty-two uses the game's measure, the others are pieces attached to the ball. Layer 2 is where this is repaired: every player without the ball occupies the space worth most to his team, starting from his role, instead of standing at a calculated point.

## Layer 2 · Positioning and each role's responsibilities (approved by the maintainer)

Modern football: not position, occupation of space (ADR-052's 13 November note).

**A role is a set of functions, not a point.** The full-back coming inside remains a full-back, the centre-forward coming towards the ball remains a centre-forward: what changes is the space they occupy. For each role: the starting zone (the corridor and the line), responsibilities in every phase, relationships (whom to pair with, whom not to overlap).

**The language of space,** what every player perceives: five corridors (two flanks, two half-spaces, the centre); the opponents' lines (the first pressing line, the midfield line, the last); the spaces between the lines. The rules of occupation: never two teammates in the same corridor and on the same line; someone gives width, someone depth; always a passing line for whoever has the ball; always someone behind the ball (preventive defence).

**How it works in the engine (LUNA).** The player without the ball does not go to a calculated point: he looks at the spaces around his starting zone and chooses the one worth most to the team, with layer 1's measure. How much a space is worth: the threat if the ball were played there, the clean passing line it gives, the structure (not overlapping teammates), the risk if the ball were lost now; without the ball, which dangerous space he closes. The role says where he starts and which responsibilities come first; his characteristics how well he reads the moment; tactics (layer 4) shift the zone and add responsibilities. It replaces, with its ADR, `shape.rs`'s geometric formula as the way of choosing the place: the formation remains as the starting zone.

### The basic roles

A few basic roles; the variants (inverted full-back, false nine, sweeping goalkeeper, inverted-foot winger) are responsibilities the coach assigns on the board (decision AL), with their fine calibration (maintainer).

| Role | With the ball | Without the ball | In transitions |
|---|---|---|---|
| **Goalkeeper** | takes part in build-up, the extra man behind; chooses short or long | defends the goal and the space behind the line (sweeping goalkeeper) | as soon as won, restarts immediately with hand or foot |
| **Centre-back** | builds: widens outside the box, carries the ball into free space, breaks the first line | leads the line, covers, marks in the box, stands between man and goal | as soon as lost, protects the depth |
| **Full-back** | gives width, or comes into the half-space, overlaps | closes his flank, squeezes when the ball is far | as soon as lost drops back, as soon as won pushes |
| **Holding midfielder, deep playmaker** | the low apex: always a passing line, switches play | protects the centre in front of the defence, steps up | first to counter-press or to cover |
| **Box-to-box, interior** | occupies the half-space between the lines, makes runs beyond | comes out pressing, covers the half-space | arrives in the box, or drops back |
| **Attacking midfielder** | receives between the lines, turns, finishes the move | first pressing on the opponents' low apex | makes himself available for the break |
| **Winger, wide forward** | width and one-on-one, or comes inside | follows the opposing full-back, or presses the centre-back | attacks depth, or tracks back |
| **Centre-forward** | the reference: attacks depth, comes towards the ball, flicks on, occupies the centre-backs | first pressing: chooses where to push the carrier | first to press, or makes himself available for the break |
| **Second striker** | between the lines and into depth, links play with the centre-forward | presses the low apex | drops off to receive |

### Where they come from (maintainer)

- **The zones and basic responsibilities** are grade 2, measured on real Metrica tracking (average positions per role and per phase, who presses, who stays behind); the sample (two matches) is to be widened.
- **Coaching manuals also represent a tendency** (maintainer): they are a source, like tracking, of what a player of that role tends to do; they are cited.
- **Preventive defence:** how many stay behind the ball when attacking (usually three plus two in modern football) is a choice of the coach's idea of the game (layer 4); layer 2 says who is responsible for it in the base formation.

## Layer 3 · The paired units (approved by the maintainer)

Much of the game arises from small units, pairs and triangles that know each other. Understanding already exists (decision BB): how well one predicts the other, grown from successful plays together. This layer says what a paired unit does that a new pair does not:

- **complementary movements:** if my teammate comes short, I go long, because I know he will do it;
- **division of labour without speaking:** who comes out, who covers, who goes on the ball.

Without understanding, two teammates go on the same ball, or both leave it (seen by the maintainer watching the match, 17 November).

### The units of modern football

| Unit | What it does when paired |
|---|---|
| **Goalkeeper and centre-backs** | who comes out on the high ball and who stays; the safe back-pass; the line stepping up and the goalkeeper covering the space behind |
| **The two centre-backs** | one comes out, the other covers (stepping up); who takes the centre-forward; who builds and who stays |
| **Full-back and winger, the flank chain** | the overlap or the underlap; who gives width (never both wide); doubling up in defence; one covers the other |
| **Holding midfielder and centre-backs, the double pivot** | one drops to take the ball, the other stays; the covers in front of the defence |
| **The flank triangle** (box-to-box, winger, full-back) | rotations: if one moves, another occupies his space; the triangle to escape pressure |
| **The two strikers, or striker and attacking midfielder** | opposite movements: one comes towards the ball, the other attacks depth; the flick-on; the one-two |
| **Taker and jumper on set pieces** | the timing of the cross and of the run |

### How it works in the engine (LUNA)

1. **Every pair of teammates has its own understanding,** not just those in the table: the table says where it weighs most, for nearby roles. **Pairs are automatic** (maintainer): the coach can take them into account in the formation, but does not declare them.
2. **The complementary movement arises from prediction:** the better a player predicts his teammate, the more the space he chooses with the measure (layer 2) takes into account where the other will go. No script: a new pair mistimes, a paired one does not.
3. **Initial understanding arises from facts** (youth academy together, seasons at the same club), then grows and declines with plays.
4. **Players talk to each other** (maintainer): "leave it!", "I'll go!", "man!". A call is an act with its tick, like messages from the bench (decision AP); unlike the bench, on the pitch **whoever is near hears it**, as really happens (here there is no frustration for the player: it is the physics of the pitch, not his command). Whoever hears it follows it as far as he trusts, i.e. as strong as the understanding is; and successful calls make understanding grow. These are the calls that prevent two players on the same ball.
5. **The captain's and leaders' voices weigh more** (maintainer, decision AO): the teammate pays more attention.

### The tests

- **Twins:** two pairs of centre-backs identical except for understanding, the same long ball, and the paired one has one going and one covering, the new one goes in two or stays in two; the same flank chain with and without understanding, and the paired one never finds itself both wide.
- **Calls:** a loose ball between two teammates, one calls, and the other leaves it.

## Part 1 · The footballer's tendencies

Each tendency: what a real footballer does; on which characteristics depends how well he does it; how it is proven (a scene test: a fixed situation, the expected behaviour with its margins).

### The cognitive chain, the proof and the state in the engine (2026-11-19)

The catalogue says *what* the footballer does; this table says *how he gets there* (perceives → reads → chooses), *how it is verified*, and *where we really are*. It is the LUNA filter applied to the background: a tendency without a chain is an eye-balled behaviour, one without a proof is not verifiable, one without an honest state makes you believe the engine does things it does not. The "not found" entries are not assertions: they are the work that remains.

Verified row by row against the code on 2026-11-20: every entry now has a `file:line` reference (or the explicit statement that the code is not there). The numbers cited come from seed 42's record (81,567 decisions) and from SIM 163's 60 matches.

| # | Tendency | Cognitive chain | Proven with | State in the engine |
|---|---|---|---|---|
| 1 | Knowing where he is | perceives gazes → reads where ball, goals, seen neighbours are → orients himself before receiving | declared test (gaze vs none), not written | `perception.rs:106,218`, `state.rs:1266,1279`, `scanning.json`; last-glance perception, not omniscient |
| 2 | Standing in the right place | perceives ball, man, goal, role zone → reads which space is worth it → keeps adjusting | `he_closes_the_space_an_opponent_can_be_played_into`, `the_reader_leaves_the_given_place_the_blind_man_keeps_it` (SIM 165, puppet twin) | implemented in SIM 165: `choose_closed_place` (today `ds-orchestrator/src/offball.rs::ClosedPlaceScene`, ADR-071 §5 note 2026-11-21) weighs with the player's reading the line in his corridor when nobody can reach it; adjacent corridors remain weighted by play, the zone remains discipline (ADR-071 §5 amended) |
| 3 | Pacing his effort | perceives the game's distance and pressure → reads how much he needs to run → walks or sprints | no dedicated twin | `fatigue.rs:99,115`, `offball.rs:1088 work_share`, `spatial.rs:1820-1906`; walking is an effect of distance from the target, not an explicit act |
| 4 | Whoever arrives first goes | perceives loose ball, distances, teammates, opponent → reads who arrives first → goes or covers | `the_nearest_goes_for_a_loose_ball_at_any_distance`, `the_better_reader_goes_second_for_a_loose_ball`, `a_teammate_he_knows_yields_the_loose_ball` | implemented (`offball.rs:406`), but rank 0 goes even at 60 m and rank 1 enters 36/1921 times |
| 5 | Whoever misses it turns | perceives the ball behind or beside him → reads if he is still the closest → goes back for it | `golden_scenes.rs:19` (OI-123) | emergent: `control_spill` (`lib.rs:874`) → loose ball → rewin; no dedicated "turn" act |
| 6 | Near his own goal | perceives a loose ball in the box → reads the danger → takes or clears immediately | no dedicated twin | partial: `clear_candidate` (`read.rs:1176`, 2500 cm zone), `technique.rs:97` goalkeeper in the box; no rule "a loose ball does not stay in the box" |
| 7 | High balls | perceives ball in the air, descent point, who can get there → reads who takes it and who covers → goes if he gets there | `the_second_reaches_the_near_ball_and_holds_for_the_far_one` (SIM 164), `tick_record.rs:459` | implemented in SIM 164 (ADR-081 C): every high ball, both sides; the second man has his true rank and the race decides. Before, only defended side + flight pass |
| 8 | Ball ahead, protected | perceives the opponent arriving → reads where to put his body → keeps the ball in front | `in_a_dribble_the_ball_is_ahead` (`golden_scenes.rs:265`) | implemented: `carry_the_ball`→`follow_carrier` (`technique.rs:1031`), shield in `lib.rs:890` |
| 9 | Head up and choose | perceives space, pressure, position → reads the value of keeping, passing, advancing, shooting → chooses | `a_marked_mate_is_still_a_pass_option` (`read.rs`, DD-81); `actor.rs:61`, `choice.rs:139` | active (ADR-052); from SIM 219 all passing options remain available and space grades them (`freedom_share`, ADR-040), does not suppress them |
| 10 | Safe near the goal | perceives the distance from his own goal → reads the acceptable risk → plays simple or risky | `shot_choice.json:14 clear_zone_cm=2500` | partial: `risk_appetite` is a fixed latent (`actor.rs:79-81`), does not grow with distance; only the clearance is distance-dependent |
| 11 | Advance when you can | perceives space ahead → reads that forward is better → passes or carries forward | `a_pass_forward_brings_more_than_a_pass_back` (`read.rs:2356`); golden 23/53/24 against 31/53/16 real | implemented, but forward passes remain below the real (OI-100) |
| 12 | Make himself available | perceives carrier, marker, lines → reads where the line is clean → moves | `a_marked_player_near_the_ball_offers` (`offball.rs:588`) | implemented (`with_mate.values.offer`, `offball.rs:336`) |
| 13 | Give width | perceives who is wide and the corridors → reads that a wide pitch is needed → stays or comes back wide | `the_wide_man_holds_the_touchline_on_the_ball_side` (`shape.rs:208`), `instructions.rs:89` | implemented: `shape.rs:87,107-112`; the tests are formation/coaching, not the behavioural twin |
| 14 | Give depth | perceives the space behind the last line and the time → reads if he arrives before the defender → attacks | `with_room_behind_the_line_some_run` (`offball.rs:605`) | implemented with `race` on his own stride |
| 15 | Move for a teammate | perceives a marked teammate and the defender → reads that he frees him by taking the man away → comes towards the ball | no twin | **not found**: `OffBallAct` has no "third man" act; `mate_ball` has no "takes the defender away" term |
| 16 | Attackers are not still | perceives phase and space → reads come short, depth, switch side → moves | `a_midfielder_asked_to_run_waits_on_the_last_line` (`instructions.rs`) — only if asked; from SIM 225 the striker waits on the line even without an order (ADR-118) | **not found** as autonomous behaviour: attackers use generic `choose_place`; 72% of decisions are "stand still" |
| 17 | The nearest goes on the carrier | perceives carrier, distance, teammates → reads who delays him → presses without going in empty | `nobody_chases_a_dead_ball`, `the_disciplined_player_keeps_his_place` | implemented (`Press`, `offball.rs:187`), but only 868 presses on 81,567 decisions (1.1%) |
| 18 | The second covers | perceives the pressing teammate and the space behind → reads if the first was beaten → covers | `behind_the_presser_he_covers` (`offball.rs:703`) | implemented (`Cover`, `offball.rs:203`), but chosen in 0.5% of decisions |
| 19 | The others squeeze | perceives ball far, centre, goal → reads the dangerous space → squeezes | `state.rs:1962,1986` | partial: `danger * soon` (`state.rs:861-868`) makes the defender drop back when a man can be played into his zone; only the closest to the danger moves, the others stay |
| 20 | Between man and goal | perceives man and goal → reads which side to cover → gets goal-side | `the_nearest_marks_the_man` (`offball.rs:626`) | implemented (`Mark`, `offball.rs:316`; `man_to_mark` `state.rs:623`) |
| 21 | No men left in the box | perceives nearby men in the box → reads who is free → marks | no twin | **not found**: generic `man_to_mark` applies everywhere; in the box only the goalkeeper (`technique.rs:97`) and the challenge (`duels.rs:208-219`) |
| 22 | Near his own box he wins it back | perceives an opponent's ball in the zone → reads the danger → attacks and closes the lines | no twin | **not found** as a dedicated rule: `defend()` (`offball.rs:156-220`) weights the space towards his own goal, that is enough |
| 23 | As soon as lost | perceives the lost ball → reads who is near → counter-presses or drops back | no twin | partial: window `spatial.rs:753-763`, `OnLoss::CounterPress→Press` (near) / `DropBack→Hold` |
| 24 | As soon as won | perceives the won ball and space → reads whether to play forward → first pass forward | no twin | partial: `OnWin::Counter→Run`, `Keep→Offer` (`spatial.rs:959-961`), block pushed forward (`shape.rs:116-121`); the first forward pass is not guaranteed |
| 25 | He goes to the ball | perceives a dead ball and who takes it → reads that the restart waits → goes | `no_restart_stops_the_match` (`golden_scenes.rs:241`) | implemented: `call_restart`/`send` (`set_pieces.rs:77,97`), ADR-080 SIM 163 |
| 26 | He takes his place | perceives a dead ball and role → reads marking and movements → takes position | `nobody_moves_faster_than_his_legs` (`golden_scenes.rs:68`) | implemented: `place_for_restart`, `clear_the_spot`, `form_wall` (`set_pieces.rs:62,270,451`); no dedicated test of attacking movements from the board |
| 27 | After the goal | perceives the goal → reads the time to return → celebrates and comes back | `after_a_goal_the_kick_off_waits_and_the_sides_are_in_their_halves` (`golden_scenes.rs:122`) | partial: return + wait (`set_pieces.rs:74-130`), narration (`ds-narrative:287-297`); no celebration act |
| 28 | The throw is thrown | perceives teammates on the flank → reads who is receivable → throws with the hands, does not kick and cannot score directly | `a_throw_in_is_only_a_throw_to_a_mate` (`read.rs`), `a_direct_throw_into_the_goal_is_not_a_goal` (`ball.rs`) | implemented from SIM 226 (ADR-119): the rule fixes the gesture, the choice of receiver stays with the taker; no direct goal |

**Entry 9, read with LUNA and real match (DD-81, 26 November 2026).** The carrier sees the marked teammate: it is he who chooses HOW to execute — the threaded pass between two men, the lay-off to whoever comes short, the safe back-pass — not the board taking the option away from him. In a real match the pass to a marked man is a choice, often the cleverest; space makes it more or less convenient, not impossible. The twin `a_marked_mate_is_still_a_pass_option` puts the same pass with the marker at 50 cm and at 25 m: the option exists in both cases and is worth less in the first. No new number: space's measure is already `freedom_share` (ADR-040).

**Entry 11, read with LUNA and real match (DD-91(d), 27 November 2026).** If there is no space ahead, the same carrier heads up and turns the ball; if even the turn is not clean, he consolidates looking for space forward or back. The *finger* is the occupied space, the `Pass` event and the carry; the *moon* is the man re-reading the scene and choosing how: the chain is a reading tendency, not an order of gestures, and no option is to be removed (preferences-010). Twin `when_space_ahead_closes_the_carrier_circulates` (`read.rs`): with space he chooses the carry, with a man 2 m ahead he chooses the pass, and pass and carry remain candidates in both scenes. The raw Wyscout has no defenders' positions, so it does not prove causality; it does not explain the volume of passes (RUN 89).

**Entry 12, read with LUNA and real match (DD-92, 27 November 2026).** The goalkeeper does not decide whether the goal is there: he sees the ball arriving, dives and uses the same reach the shooter imagines and the wall uses (`standing_reach_cm`, `reach_cm`). The *finger* is the crossing and the `Save`/`Goal` event; the *moon* is the man executing, not a filter on the report. Twin `moving_only_the_keeper_across_gives_one_save_boundary` (`keeper.rs`): changing only his lateral position the save crosses a geometric boundary once; `more_time_more_reach` verifies that the same reach moves both the imagined choice and the execution. The raw Wyscout gives neither the goalkeeper's position nor shot placement, so conversion remains a question of definition, not calibration (A5-bis).

**Entry 13, read with LUNA and real match (DD-93, 27 November 2026).** On the high ball every man reads height, descent and teammates and chooses HOW to jump: the *finger* is the flight, the contenders' steps and the `Duel{aerial:true}` event, the *moon* is the same player arriving or covering. The twin `the_second_reaches_the_near_ball_and_holds_for_the_far_one` (SIM 164, ADR-081 C) verifies that the second man takes the near ball and covers the far one, without removing options. Wyscout counts halved rows per player (0.5 per row) and the "contested" fraction changes with the window (19% at the same second, 85% within 1 s); the dump has no height, trajectory or jump. It is not the duel unit the engine emits in the same tick: no window taken from the table and no new model (A5-bis).

**Entry 14, read with LUNA and real match (DD-94, 27 November 2026).** The ball crosses the touchline, the `Interruption` arrives and they go to take the throw: the *finger* is the exit and the `ThrowIn`, the *moon* is the player who already has the option of kicking into touch (`pressed_with_nothing_on_he_puts_it_into_touch`) and chooses HOW to contest, not a "send it out" gesture that the report does not record. The twin `no_restart_stops_the_match` verifies that the restart waits for whoever must take it. Emission and geometry stay those of Law 9 (ball wholly out): 99.6% of the 16,235 raw throw-ins follow an interruption and the 31.2% temporal proximity is not attribution. No new lookahead or threshold (A5-bis).

### 1.1 Always

1. **Knowing where he is.** Every footballer always knows where the ball is, where the two goals are, where teammates and nearby opponents he has looked at are. He looks around before receiving (gaze, already in L0). *Depends on:* vision, concentration. *Test:* a player who receives after looking around chooses better than an identical one who did not.
2. **Standing in the right place relative to ball, man and goal.** Position is not a fixed point: it is a point relative to the ball, the opponent and the goal, constantly adjusted. *Depends on:* game reading, concentration; tactics give the starting point.
3. **Pacing his effort.** You do not run for nothing: you walk when the play is far, sprint when needed. *Depends on:* game reading, endurance, work rate.

### 1.2 The loose ball

4. **Whoever arrives first goes.** A loose ball always has someone claiming it: the player who thinks he can get there first (on his perception) goes; the others nearby prepare for the second ball or cover. A dead ball at a player's feet is his. *Depends on:* game reading, reactivity, acceleration. *Test:* a dead ball next to a player is taken by him; between two players, whoever arrives first goes, and the other does not chase it blindly.
5. **Whoever misses it turns and looks for it.** A bad control does not end there: the player realises the ball stayed behind or beside him and goes back for it, if he is still the closest. *Depends on:* body control, reactivity, concentration.
6. **Near his own goal, no ball stays loose.** In front of his own box a loose ball is taken or cleared, immediately; leaving it there is the greatest danger. *Depends on:* reading, decision, risk management. *Test:* a loose ball in the penalty area does not stay there more than an instant if a defender is near.
7. **High balls: you go where it comes down.** You read where the ball comes down; whoever gets there better goes and attacks the ball; the others take the second ball, and the team shortens together. You do not come out early to take it if you cannot get there. *Depends on:* reading, heading, jumping, courage. *Test:* on a long ball only one defender goes to contest, one covers behind, the line steps up or down together.

### 1.3 With the ball

8. **The ball ahead, protected.** Whoever carries keeps the ball in front of his foot, and his body between the ball and the opponent; the ball never stays behind whoever carries it, except after a bad control. *Depends on:* dribbling, first touch, body control. *Test:* while carrying, the ball is ahead, in the direction of the run.
9. **Head up and choose.** Keep, pass, advance, shoot, according to space, pressure and position on the pitch. *Depends on:* vision, decision, risk management.
10. **Safe near his own goal, brave near the other.** The risk accepted grows with the distance from his own goal. *Depends on:* risk management, composure.
11. **Advance when you can.** If there is space ahead, you go forward: with the ball at your foot or with a pass towards the opponents' goal. The sideways or backward pass is for when you cannot go forward. *Depends on:* vision, decision, courage.

### 1.4 Without the ball, the ball is ours

12. **Make himself available.** Whoever is near the carrier gives him a clean passing line, with the right angle and distance, not behind an opponent and not in line with a teammate. *Depends on:* reading, vision.
13. **Give width.** Someone keeps the pitch wide, so the pitch is big for whoever has the ball.
14. **Give depth: attack the space.** When a space opens behind the opponents' line, whoever can goes, with the right timing to stay onside. *Depends on:* reading, acceleration, speed.
15. **Move for a teammate.** You also move to free a space for another: coming short to take the defender away, the third man. *Depends on:* reading, vision, work rate.
16. **Attackers are not still.** They come short to receive, attack depth, change side, and when the ball is lost they are the first to press. *Depends on:* reading, work rate, endurance.

### 1.5 Without the ball, the ball is theirs

17. **The nearest goes on the carrier.** He delays him, closes his way to goal, pushes him where the team wants; he does not go in empty. *Depends on:* reading, tackling, aggressiveness, work rate.
18. **The second covers.** Whoever is behind the first covers the space if the first is beaten.
19. **The others squeeze.** The team squeezes towards the centre and towards the goal; whoever is far from the ball balances, does not chase it.
20. **Between man and goal.** Whoever marks always stays on his own goal's side; follows the opponent's run beyond him.
21. **No men left free in the box.** In the box you mark: everyone knows who is near him.
22. **Near his own box he wins it back.** An opponent's ball near his own box is not watched: the nearest attacks it, the others close the lines.

### 1.6 The transitions

23. **As soon as lost:** whoever is near the ball presses it immediately; the others drop back towards their own goal and reorganise. *Depends on:* reactivity, work rate.
24. **As soon as won:** the first thought is forward; if there is space, you play forward immediately, if not you put the ball somewhere safe.

### 1.7 Dead balls and breaks

25. **He goes to the ball.** Whoever takes a throw-in, a corner or a free kick goes to it running or walking, and the restart waits for him to arrive; nobody appears on the ball.
26. **He takes his place.** The others take position for the restart: the marking in defence, the movements in attack (from tactics).
27. **After the goal.** Whoever scores celebrates, then everyone returns to midfield calmly; time passes.
28. **The throw is thrown.** Whoever takes the throw reads his teammates and chooses whom to throw to with his hands; he does not kick it and cannot score directly (ADR-119, SIM 226).

## Part 2 · The tactical tendencies (from the board)

They belong to the team, the coach decides them, and they change before and during the match (decisions AL, AG). Players execute them with part 1's tendencies, filtered by discipline.

- **The shape per phase and per third of the pitch:** building from the back (the goalkeeper with the ball: where the centre-backs widen, how far the full-backs push, who comes to take the ball), development, final third; without the ball the high press, the medium block, the low defence.
- **Each one's responsibilities:** who comes out pressing, who covers, who stays in preventive defence, who attacks depth, who comes towards the ball.
- **The pressing:** the height, the triggers (the back-pass, the bad control, the ball to the full-back), where the carrier is pushed.
- **The block:** the line's height, the width, the distance between departments.
- **The marking:** zonal, man, mixed; on set pieces.
- **The transitions:** counter-press or drop; break or keep the ball.
- **The tempo and the risk:** direct or patient play.
- **The set pieces:** the drawn routines.

## Part 3 · How it is proven

1. **First the scenes.** Every tendency has its scene test: a fixed situation (the loose ball next to the defender, the goalkeeper with the ball, the long ball), the expected behaviour with its margins, deterministic. Scenes are also watched in the GUI: someone with an eye for football sees whether it is right.
2. **Then the twins.** Two players identical except for one characteristic (reading, discipline), and the tendency shows more in the better one.
3. **Then the measures on the real, grade 2,** on Metrica tracking and Wyscout events: how long possession stays in the opponents' half, where players stand when the goalkeeper has the ball, how far attackers are from the ball, how long a loose ball lasts, the direction of passes.
4. **Only afterwards, calibration** of the statistics (decision L).

## Part 4 · What remains for pure errors

Some things seen watching the match are not tendencies, but errors to fix immediately: teleporting at restarts (tendency 25 says what must happen), the ball following whoever carries it one step late (tendency 8), the view's referee standing on the ball, instructions that cannot be seen, Cargo warnings.

## Choices to make with the maintainer

- [ ] Part 1's tendencies: is something missing, is something to remove?
- [ ] Do work rate and game reading hold off-ball tendencies on their own, or is another characteristic needed (experience as a root of its own, instead of as growth of the cognitive family)?
- [ ] The order: the tendencies of the loose ball, the ball at the foot and restarts (1.2, 1.3, 1.7) first, because they are the most visible?
