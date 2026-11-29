# ADR-085 — One repertoire, every gesture distinguished (OI-129)

- **Status:** Accepted — DD-25, maintainer directives of 2026-11-20: "make a single ADR for ALL the gestures, distinguishing them clearly", "you must help me put them all in", "use the LUNA filter", "the examples I give you give you a direction, it is up to you to expand the horizon to be as complete as possible". *[translated]*
- **Date:** 2026-11-20
- **Decision:** how the **whole** technical repertoire enters the engine: not as new event types with their own rules, but as choices of the same player
- **Builds on:** ADR-051 (every act has its roots), ADR-084 (the possession is the movement), `L0-match/design/ACTIONS.md` (the catalogue, first census)

## The LUNA filter

The maintainer gives examples — threaded pass, backheel, threaded header from a high
ball, aerial control that beats the man, stepover — and then corrects twice:
"technical gestures are not only 5" and "the examples I give you give you a direction, it is up to you to expand the horizon to be as complete as possible". *[translated]*
The examples point the way; the catalogue must be extended to cover
everything a footballer can do, with the ball and without, and it is open: new
combinations of finger, contact, space and intent are new gestures, not new
puppets. "Everything always dependent on one's own cognitive, psychological, physical and technical abilities." *[translated]*

**The finger** is what changes from one gesture to another: the foot, the heel, the
head, the knee, the chest, the goalkeeper's hands, the body feinting, the height of the ball,
the moment of contact, the direction.

**LUNA** is what never changes: the same player, from the first to the last
minute, with his identity and his cognitive, psychological, physical
and technical abilities, who reads his position on the pitch, the opponents and his team-mates
(or not) and chooses. Fatigue changes and having the ball changes: who he
is does not change. There is no "backheel man" or "overhead man": there is a
footballer who in that scene chooses that gesture because his qualities and his
reading make it the best one.

Each row of the catalogue therefore has two twin columns: **finger** (what
changes) and **LUNA** (the identity that stays). A gesture is admitted only if both can be
filled in. If making it work requires changing LUNA — a new rule, a new role,
an event that commands the act — it is not a gesture: it
is a puppet and is rejected. Adding `EventType::Backheel` with a threshold, or
`EventType::Stepover` triggered at a distance, would bring the gesture to the
player instead of being something he does. Every gesture is a **choice** with quantities read from the roots already declared in
[`CHARACTERISTICS-AND-ABILITIES.md`](../../L0-match/design/CHARACTERISTICS-AND-ABILITIES.md):
no new numbers, no die, no bonus, no script.

## Real match

The same footballer, with the same identity, does different things because he sees
different things. The threaded pass is the passer who sees the space behind the last
defender and the team-mate attacking it, and puts the ball where the two
meet. The backheel is the footballer who has a man in front and a team-mate
behind and chooses to play the ball with his heel. The threaded header is the
same gesture with the head on a high ball. Aerial control and the stepover
are ways of beating the man: the first brings the ball down while going past him,
the second sends the body one way and the ball the other. The overhead kick, the volley, the chip over the goalkeeper, the headed clearance, the
sliding tackle are all different ways of answering the same scene.
In every case LUNA is the same: the player who reads and chooses with his
qualities.

## How one gesture is distinguished from another

A gesture is not distinguished by the event's name, but by five questions about the
**finger**, always with the same **LUNA**:

1. **Who chooses:** whoever has the ball, whoever receives it, whoever contests it in the air, whoever
   defends, whoever takes a restart. (LUNA is that player, not a new
   role.)
2. **The finger:** foot (right/left, inside/outside, toe, sole), heel,
   head (forehead, back of the head), knee, chest, thigh, goalkeeper's hands, or just the
   body (feint, shoulder, step).
3. **The contact:** stationary ball, moving (first time), in the air, falling,
   after a bounce, between two touches, on the ground, on the volley, on the half-volley.
4. **The direction and the space:** forward, backward, to the side, into the space in front
   of a team-mate, behind the line, away from one's own goal, between the hands,
   over the opponent, around the wall.
5. **The intent:** to hold, pass, thread, cross, shoot, clear,
   beat the man, stop, release, move off the mark.

The repertoire is open because new combinations of these answers are new gestures. Every gesture, however, enters by the same rule: a row, the roots, the
twin, visibility.

## Choosing, recombining, inventing (the L0/L2 boundary)

The maintainer asks whether a player with very high technique could "invent
new ones". Yes, but three levels must be distinguished, and only two are L0:

1. **Choosing a rare gesture.** The footballer with high technique and creativity sees
   the backheel, the threaded header, the stepover where others see only the
   short pass. He invents nothing: he chooses a gesture the repertoire already
   contains. The engine already does this — `creativity` modulates the visibility filter
   of rare options in `choice.rs` (ADR-052, plan 10b) — and here it is extended to
   the whole catalogue. **This is not exaggeration**: it is the level we are implementing.
2. **Recombining the finger.** A new gesture as a combination of the five
   questions — for example the first-time backheel on a moving ball, or the
   body feint followed by aerial control — does not require a
   new ability: it uses the same roots in a different scene. The catalogue is open precisely
   for this. **This is not exaggeration**: it is one new row in a family, with the
   same twin and no new numbers.
3. **Inventing a motor gesture never seen.** A movement nobody has made,
   that requires a new ability or growth of the latent. Here LUNA
   changes: it is no longer the same athlete with his qualities, it is an athlete who has
   learned something. In L0 the latents are stable (degenerate case) and growth
   belongs to L2 (ADR-060, the career that builds). **At L0 this is exaggeration**, and if it were implemented with a rule it would be a disguised
   puppet: the gesture would arrive at the player instead of being born from his
   qualities. It is left to L2, with an explicit reference in ADR-060.

With LUNA: at levels 1 and 2 the **finger** changes, LUNA is always the same
player choosing with his abilities. At level 3 LUNA itself would change: that is why it is not L0.

The maintainer adds the complement: "players with less technique manage to do only some tricks". *[translated]*
The catalogue above is that of the **population**: no footballer possesses it whole. Whoever has very high technique draws on almost all the
rows; whoever has less sees and performs only some of them. This is not a list of gestures
assigned by category — that would be a script — but the filter of roots that already
exists: `creativity` decides which rare options are seen, `first_touch`,
`dribbling`, `heading`, `foot` and the other roots decide whether the execution is
good enough to be chosen. What changes is the **available subset**, not
the identity: LUNA remains the same player, with his qualities. The twin of
every gesture must therefore show that two players identical except for one
root choose or perform a different subset.

## Hidden characteristics are the player: specialisation is acquired in L2 and expressed in L0

The maintainer adds: "the hidden characteristics that form the visible abilities are the individual player, then as in real life everyone chooses what to specialise in based on their own abilities to maximise their impact on the match (at least this work should be supported by the fitness coaches and the coach)", and corrects: "to some extent it should also be L0". *[translated]*

Four facts, already in the doctrine, must be kept distinct:

1. **Hidden characteristics are the player.** They are Plane A
   (ADR-003), keyed-derived from identity and the world's seed
   (ADR-029): they are neither a role nor a table of categories. Visible abilities
   are how those characteristics express themselves in the scene read.
2. **Specialisation is a choice over time, not during the match.**
   ADR-060 puts player development in L2 — training that grows
   characteristics, individual plans, age and decline — and the coaches as
   actors (assistant, fitness coach, analysts, doctors); it puts in L1
   the match-day coach with eleven, bench, phases and instructions
   (ADR-059). The coach assists by saying what to prioritise, the fitness coach
   works on the body: neither writes a new gesture inside the player
   during the match.
3. **The expression of specialisation is L0.** In a match the latents are
   stable, but the profile the player has built must change what he
   sees and chooses in the same scene: which gestures enter his field of
   options, which gesture he prefers, how he maximises impact with the qualities he
   has. This already exists in part: `creativity` modulates the visibility of `Through` and
   `Loft` in `choice.rs`, and the roots command the quantities. Where two players
   with different roots choose exactly the same gesture in the same scene,
   that is an L0 shortcoming, to be corrected one cause at a time with the
   twin — not a new `specialization` root, not a gesture table per category.
4. **What is not L0** is growing the latent, changing speciality in the middle of
   a match or assigning a specialist label: it would change LUNA and
   it would be the coaches writing the gesture inside the player.

With LUNA: hidden characteristics **are LUNA**; the gesture is the finger. Specialisation changes which fingers are available over the course of the career
(L2) and which the player chooses in a given scene (L0): in both cases
it remains the same player. The twin of every gesture compares players different
by one root, not by a speciality label. Only growth and
instructions require a separate decision with an L2 specification (individual
development) and an L1 interface (instructions); expression in the match is instead
the task of this ADR and of its `SIM_VERSION`s.

## The catalogue, family by family

**Status:** ✓ exists and the quantities read the roots; ◐ exists but some quantity
is a rule; — missing; 👁 exists but whoever is watching does not see it; **to be surveyed** = the
gesture is known in football but has not yet been verified in the code: the first
action is to say where it is, not to invent it. The roots are those declared;
no new ones.

### 1. The body (everyone)

LUNA is the player moving: what changes is the manner of the movement, not who
moves.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Walking, running, sprinting | The legs, the rhythm | The player moving | max speed, explosive force, weight; fatigue | ✓ |
| Accelerating, setting off again | The initial push | The player moving | explosive force, acceleration | ✓ |
| Braking, stopping | The body arresting itself | The player moving | body control | ✓ |
| Turning, changing direction, pivot | The body changing axis | The player moving | joint mobility, body control, weight | ✓ |
| Jumping, landing | The legs pushing and absorbing | The player moving | explosive force, height, joint mobility | ◐ |
| Diving, falling, getting up | The body throwing itself | The player moving | body control, courage | to be surveyed (goalkeeper's jump ✓) |
| Lasting the 90 minutes | Everything, wearing out | The player moving | endurance | ✓ |

### 2. The eyes and the mind

LUNA is the player reading: what changes is what he notices and the time he takes,
not his identity.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Looking around, scanning | The eyes, the cone | The player reading | vision, game reading | ✓ |
| Reading the game, anticipating | What is noticed | The player reading | game reading | ✓ |
| Deciding | The time he takes | The player reading | decision making, concentration, crowding, fatigue | ✓ |
| Managing risk | How much he is willing to lose | The player reading | risk_management | ✓ |
| Concentrating, being distracted | How much attention is kept | The player reading | concentration | ◐ |
| Communicating (shouting, gesturing) | The voice, the hands | The player reading | — | to be surveyed |

### 3. Reception and first control

LUNA is whoever receives: what changes is the part of the body and the way the ball
is tamed, not the player.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Foot control (inside, outside, sole) | The foot cushioning | Whoever receives | first touch, foot, body control | ✓ (the foot as finger missing) |
| Chest control | The chest | Whoever receives | first touch, body control | to be surveyed |
| Thigh or knee control | The thigh, the knee | Whoever receives | first touch, body control | to be surveyed |
| Head control | The forehead, the back of the head | Whoever receives | first touch, heading, body control | to be surveyed |
| First-time control (first intention) | The contact without stopping | Whoever receives | first touch, game reading | ◐ (first-time shot tried and removed) |
| Control while running, damping | The lengthening step | Whoever receives | first touch, dribbling, acceleration | ◐ (OI-123) |
| Aerial control, bringing down | The high ball coming down under control | Whoever receives | first touch, body control, heading | — |
| Receiving turning | The body rotating | Whoever receives | first touch, body control, joint mobility | to be surveyed |
| Receiving on the ground, trapping | The foot blocking | Whoever receives | first touch | to be surveyed |
| Flicking away, deflection | The foot letting it pass | Whoever receives | first touch, passing | to be surveyed |

This is not a new gesture but the logic of an already surveyed act: **control under
pressure** — the opponent waiting and the ball between two touches — is correct in
[ADR-086](086-control-under-pressure.md) (SIM 170), with the same deterministic reading of the challenge. No new row, no new event.

### 4. Passing and build-up

LUNA is the carrier: what changes is the foot, the height, the direction, not who
plays.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Short pass | The foot, the direction | The carrier | passing, foot, vision, game reading, risk | ✓ |
| Long pass, switch of play | The foot, the height | The carrier | passing, foot, explosive force, game reading | ✓ |
| **Threaded pass into space** | The foot, the space in front of the team-mate | The carrier | game reading, vision, passing, decision making, risk | ✓ from SIM 168: chosen since SIM 79, now narrated and drawn |
| **Backheel** | The heel, ball backwards/to the side | The carrier | passing, first touch, body control, game reading | — |
| Outside-of-the-foot pass, curl | The outside of the foot | The carrier | passing, foot, body control | to be surveyed |
| Trapped pass, along the ground | The foot keeping the ball down | The carrier | passing, foot | to be surveyed |
| Chip, dink | The foot lifting | The carrier | passing, foot, explosive force | ✓ (as lob) |
| Wall pass, one-two | The foot, the team-mate returning it | The carrier | passing, game reading, decision making | to be surveyed |
| Third-man pass | The foot, the third run | The carrier | passing, game reading, vision | to be surveyed |
| Low cross, high cross, cut-back | The foot, the box | The carrier | passing, foot | ✓ |
| **Threaded header from a high ball** | The head, ball into space for a team-mate | Whoever contests the high ball | heading, first touch, game reading, vision | — |
| Chest pass, shoulder pass | The chest, the shoulder | The carrier | first touch, passing, body control | to be surveyed |
|Goalkeeper's distribution (hands, feet, roll-out) | The hands or the feet | The goalkeeper | passing, foot, vision, game reading | ✓ (hands and feet; the roll-out to be surveyed) |

### 5. Dribbling and beating the man

LUNA is the carrier: what changes is the gesture with which he beats the opponent, not who
he is.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Dribbling with head up | The feet, the ball ahead | The carrier | dribbling, run, vision | ✓ |
| Take-on, beating a man in a run | The body going past the man | The carrier | dribbling, explosive force, body control | ✓ as a duel outcome |
| **Stepover (feint, scissor)** | The body goes one way, the ball the other | The carrier | dribbling, body control, explosive force | — |
| Shoulder feint, step feint | The shoulder, the deceiving step | The carrier | body control, dribbling, game reading | to be surveyed |
| Roulette, turning on himself | The body rotating over the ball | The carrier | dribbling, body control, joint mobility | to be surveyed |
| Cruyff turn, drag-back | The ball coming back | The carrier | dribbling, first touch, body control | to be surveyed |
| Nutmeg, ball through the legs | The ball passing between the legs | The carrier | dribbling, first touch, vision | to be surveyed |
| **Aerial control + beat** | The high ball brought down and passed | Whoever contests the high ball | first touch, body control, dribbling, heading | — |
| Change of pace | The step accelerating after the feint | The carrier | dribbling, explosive force | to be surveyed |
| Shielding the ball | The body between ball and opponent | The carrier | maximal force, body control, first touch | ✓ |
| Turning with the ball | The body rotating and the ball staying | The carrier | dribbling, body control, joint mobility | to be surveyed |

### 6. Shooting and finishing

LUNA is the shooter: what changes is the foot, the contact, the height, not who shoots.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Foot shot, placed or powerful | The foot, the force | The shooter | finishing, foot, explosive force, composure | ✓ |
| **First-time shot** | The contact without control | The shooter | first touch, finishing, game reading | ◐ (tried and removed, OI-100) |
| Weak-foot shot | The other foot | The shooter | finishing, foot | ✓ |
| Volley | The foot meeting the ball in the air | The shooter | finishing, first touch, body control | to be surveyed |
| Half-volley | The foot meeting the ball after the bounce | The shooter | finishing, first touch, body control | to be surveyed |
| Header at goal | The forehead | The shooter | heading, → jump, game reading | ✓ |
| Diving header | The forehead, the body in flight | The shooter | heading, → jump, body control, courage | to be surveyed |
| Overhead kick | The foot above the head | The shooter | finishing, body control, explosive force, courage | to be surveyed |
| Chip over the goalkeeper | The foot lifting over the man | The shooter | finishing, passing, game reading | ✓ (as lob) |
| Curved shot around the wall | The outside of the foot | The shooter | finishing, foot, body control | to be surveyed |
| Follow-up on a rebound | The foot on the second ball | The shooter | finishing, reactivity, game reading | to be surveyed |
| Penalty | The foot from the spot | The taker | finishing, set pieces, composure | ✓ |
| Direct, indirect free kick | The foot, the wall | The taker | finishing, set pieces, foot | ✓ |

### 7. Defending, clearing, stopping

LUNA is the defender or the goalkeeper: what changes is the way of stopping, not who he is.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Foot or head clearance | The foot or the head, away from goal | The defender | passing, explosive force, heading | ✓ |
| Goal-line save | The body on the line | The defender | reactivity, body control, courage | to be surveyed |
| Interception | The body on the passing line | The defender | game reading, reactivity, sprint | ✓ |
| Block of a shot or pass | The body placed in front | The defender | reactivity, first touch, courage | ✓ |
| Standing challenge, jockey | The foot waiting | The defender | tackling, body control, discipline | ✓ |
| Sliding tackle | The body sliding | The defender | tackling, explosive force, body control | ✓ |
| Goalkeeper's catch, parry, spill | The hands holding or letting go | The goalkeeper | handling, body control | ✓ except the spill |
| Dive, save | The hands and the body in flight | The goalkeeper | reactivity, explosive force, height | ✓ |
| Punch | The fist sending it away | The goalkeeper | handling, explosive force | to be surveyed |
| Positioning, preparation | The body, the angle, the feet on the ground | The goalkeeper | game reading, concentration, reactivity | ◐ / — |
| Coming off his line, coming out for a cross | The legs, the hands in the box | The goalkeeper | decision making, courage, → jump | ◐ |

### 8. Aerial play

LUNA is whoever contests: what changes is the point and the manner of the impact, not the
player.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Aerial duel, timed jump | The head and the jump | Whoever contests | heading, → jump, maximal force, height | ◐ (timing missing) |
| Contested header, attacking and defending | The forehead | Whoever contests | heading, → jump, game reading | ✓ |
| Header flick, high deflection | The back of the head, the forehead deflecting | Whoever contests | heading, first touch, game reading | to be surveyed |
| Contest on a throw-in, corner, free kick | The body in the box | Whoever contests | heading, → jump, game reading | to be surveyed |

### 9. Without the ball (the read that moves)

LUNA is the player without the ball: what changes is where he goes and why, not who he is.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Holding his place | The body staying | The player without the ball | game reading, discipline | ✓ |
| Pressing | The body going at him | The player without the ball | game reading, aggressiveness, work rate | ◐ |
| Covering, tracking back, squeezing | The body returning and shortening | The player without the ball | game reading, work rate, run | ✓ |
| Marking, following the man | The body between man and goal | The player without the ball | game reading, concentration, discipline | ◐ |
| Offering for the pass | The body moving off the mark | The player without the ball | game reading, decision making | ✓ |
| Attacking the depth, moving off the mark | The legs beyond the last defender | The player without the ball | game reading, sprint | ✓ |
| Checking back to the strong foot | The body coming back towards the ball | The player without the ball | game reading, decision making | to be surveyed |
| Combining, third man running | The run opening the line | The player without the ball | game reading, vision, sprint | to be surveyed |
| Offside, holding the line | The body on the line | The player without the ball | game reading, discipline | ✓ |

### 10. Restarts

LUNA is the taker: what changes is the foot and the spot, not the player.

| Gesture | Finger (changes) | LUNA (stays) | Roots | Status |
|---|---|---|---|---|
| Kick-off, throw-in, goal kick, corner | The foot, who takes it | The taker | role, passing, set pieces | ✓ |
| Long throw, short throw | The foot, the distance | The taker | passing, set pieces | to be surveyed |
| Inswinging, outswinging corner | The foot, the curl | The taker | passing, foot, set pieces | to be surveyed |
| Free kick, penalty | The foot, shot or pass | The taker | finishing, set pieces, foot | ✓ |
| Set-piece routines | The combined run | The taker and team-mates | game reading, passing, vision | to be surveyed (L1) |

## Decision

1. **One repertoire, one ADR.** All gestures, not only five: the families above are the living catalogue, and the list is open. Every new gesture enters as a row in a family, not as a new ADR.
2. **The LUNA test for every gesture.** A gesture is accepted only if its row can be written stating together the finger that changes and the LUNA that stays. If making it work requires changing LUNA — a new rule, a new role, an event that commands the act — the gesture is rejected as a puppet.
3. **Survey first, invent later.** For every row marked `to be surveyed`, 👁 or ◐ the first action is to say where it is in the code and why it is not visible or not complete; only afterwards is the gesture written. No new quantity without a root asking for it.
4. **No special event with a rule of its own.** Where the gesture changes only the manner of the contact, it enters as a **qualifier** of the act that already exists (as `cross` and `through` do today). Only when it changes the trajectory or the chain of decisions is a new choice needed (`ChoiceKind`), taken at the point where the player already chooses, not in a separate event.
5. **Every gesture is born from the scene read.** The choice window is what the player perceives in that position: a man in front, space behind, a high ball, a team-mate running. The zone of the pitch is a factor of the scene, not a table of behaviours (ADR-084, point 5).
6. **All quantities come from the roots already declared.** No grade-3 number, no new hand-set weight, no die: a gesture's frequency changes by changing the player's qualities, not a code threshold.
7. **Every gesture has its twin.** Two players identical except for one root must choose or perform it differently; if only the act changes without the reading or ability changing, the gesture is rejected as a puppet.
8. **Every gesture must be visible** in what the observer sees: a qualified event and the corresponding movement in the tick record, so the 2.5D shows it without being updated (it reads the tick record produced by the engine).
9. **One cause at a time:** a `SIM_VERSION` +1, golden, repertoire test, twins, `fmt`, `clippy`, `cargo test --workspace`, gate `closing`, measure 42..101 and the maintainer's visual judgement. The seeds are not reduced and the assertions are not weakened. No merge into `main` without authorisation.
10. **The L0/L2 boundary:** choosing the rare gesture and recombining the finger are implemented; inventing a motor gesture never seen stays in L2 (ADR-060), because it would require growth of the latents and would change LUNA.
11. **The repertoire is individual.** The population catalogue is not possessed by all: the filter of roots (`creativity` for seeing rare options, the technical roots for execution) determines the subset of gestures each one sees and can do. No gesture table per category.
12. **Hidden characteristics are LUNA; specialisation is acquired in L2 and expressed in L0.** The player is his characteristics (Plane A, keyed derivation). Fitness coaches and the coach assist in development (ADR-060) and instructions (ADR-059); in a match the resulting profile must change options and choices in the scene, with the roots already declared and the twin as proof. No new `specialization` root.

## Order of work

A family is completed before moving to the next; within a family, survey first, then make visible, then add. The proposed order:

1. **Census — done:** for every row marked `to be surveyed`, 👁 and ◐, say where it is in the code and which root should command it, with no new code. The result is [`context/plans/L0-REPERTOIRE-CENSUS.md`](../../context/plans/L0-REPERTOIRE-CENSUS.md): two important rows emerged — `set pieces` is no longer a declared root and `communicating` has no root — to be decided before writing those gestures.
2. **With the ball — the threaded pass — done in SIM 168:** the `through` qualifier is read by the narrator ("threads it through", importance `Medium`, so visible without "every touch") and by the 2.5D (dedicated gesture). The choice and the match state do not change, the goldens stay identical; measure on 42..101 and the maintainer's visual judgement to be done.
3. **With the ball — the backheel:** a qualified step, man in front and team-mate behind.
4. **With the ball — the threaded header:** the same pass on a high ball.
5. **With the ball — aerial control:** the high ball that becomes a beat.
6. **With the ball — the stepover:** the body feint, without touching the ball.
7. **The rest of the catalogue:** family by family, in the order 3, 5, 6, 4, 7, 8, 1, 2, 9, 10, one row at a time with the same rule and the same twin.

Each step has its entry in `CHANGELOG-SIM` and its `SIM_VERSION`; the ADR stays
one and each step recalls its family and row.

## Consequences

ADR-051 and `ACTIONS.md` keep the catalogue: this ADR says **how** the gestures
of the catalogue enter the engine and extends it to the whole repertoire, it does not
replace it. ADR-084 remains the invariant of the player's identity; this ADR
is its application to the technical repertoire. OI-128 (possession as movement) and
OI-129 (the repertoire) stay open until the maintainer gives the visual
judgement on the measured matches.
