# L1 · The coach (`ds-coach`)

The plan for L1's coach plugin: what each coach chooses before the match, from what, and how he does it without dice. During the match it is L0's bench that reacts (decision T), which reads the plan written here. Decisions AF to AP (maintainer, 16 November 2026), with the real-match, LUNA and future-proofing filters.

The overview is in [`L1.md`](L1.md); in-match instructions are from [ADR-059](../../doctrine/adr/059-the-coach-speaks-during-the-match.md).

## The principle

The reference football is modern football: every club has analysts and data on every opponent, and prepares every match with a plan. The game's coach does the same. He chooses on estimates, never on plane A; his choices are geometry and intentions that the L0 engine already knows how to read; no choice changes a player's characteristic (ADR-059 §3).

## What he chooses before the match

1. **The people:** the eleven, the bench, the captain, the penalty takers, who takes free kicks and corners.
2. **The plan:** the formation and the arrangement of every phase (with the ball, in transitions, without the ball), the block's height, the width, the two transition choices, the quick instructions enabled, the individual instructions, the already-decided substitutions.
3. **The match plan on the opponent** (below, "The match plan").

How many on the bench and how many substitutions are stated by the rules, which are modular data with their season of validity.

## An actor like the players (decision AH)

The opposing coach is not a separate artificial intelligence: he is an **actor**, built like a player, and the same will go for staff and management in L2. Each chooses with his own characteristics and abilities. The chain is that of `VISION.md` §3 and `L0-match/design/CHARACTERISTICS-AND-ABILITIES.md`:

- **characteristics** are the roots: hidden (plane A, in `ds-db`'s vault, behind its door), stable for months;
- **abilities** are formulas, not data: characteristics combined in a type of situation, never saved;
- **momentary states** attenuate them, and each is visible from a sign in plane B;
- **the choice** belongs to the actor (ADR-043): he receives the perceived scene, observable facts and estimates, never a list of already-valued options, and decides with his abilities.

The `Actor` type of `ds-orchestrator`, today only the player, becomes the actor of every kind (player, coach, then staff and executive), with the same door to the vault. An ADR is needed before L1's step 5.

## The human player chooses his role (decision AI)

Whoever plays Calcio Vero is not necessarily the coach: at the start of a career he chooses his place in the club, coach, assistant, sporting director, technical director, president, CEO. For that reason **every place is occupied by an actor**, with his characteristics and abilities; the human player takes a place, and that place's choices become his, as dated inputs. All other places remain with the actors.

- **Roles are data.** Every role is declared in a sheet: which choices belong to it, what it sees and with what precision (a president does not know players' condition like the coach who trains them), whom it reports to. Every choice of every plugin declares the role it belongs to. A modder can add a role (the goalkeeping coach, the team manager) without touching the core.
- **Others' choices remain others'.** If you are the president, the formation is made by the actor coach, and you watch the match from the stands; if you are the coach, players are bought by the actor sporting director, and you ask him ([`L1-MARKET.md`](L1-MARKET.md)). You ask, propose, discuss through the role's channels; whoever decides, decides with his characteristics.
- **L1 has the mechanism, with the places L1 has.** L1's choices (formation, plan, training) are declared with their role from day one, so L2 adds roles without rewriting anything. The playable places in L1 are coach and sporting director (decision AR); the others arrive with the plugins that have their own choices (market, staff, club, finances: L2).
- The maintainer's answers on the role are below (decision AJ).

## The coach's tree

A proposal to be corrected with the maintainer branch by branch, like the players'. Characteristics arise from the club's level and from how real teams played in the reference season (the reference Wyscout's team and match data), with invented names; they are measured on the effect (grade 2) and cited in `balance/SOURCES.md`, except where stated.

**The roots, in five families:**

| Family | Characteristics |
|---|---|
| **Idea of the game** (tastes, not skill) | preferred formation, block height, width, direct or possession play, transition choices |
| **Tactical mind** | reading of the match, tactical knowledge, adaptability (how far he moves from his idea) |
| **Method** | opponent analysis (grade 3 in L1, from the club's level, until L2's staff makes it measurable), attention to condition (how much freshness weighs against the hierarchy) |
| **Character** | risk propensity (a young player, an extra attacker, the high line), composure under pressure, stubbornness |
| **Communication** | charisma, clarity, empathy (decision AM) |

**The branches, the abilities (formulas):**

| Ability | From which roots | Where it acts |
|---|---|---|
| Prepare the match plan | analysis, tactical knowledge, adaptability | before the match |
| Choose the eleven | attention to condition, risk propensity, tactical knowledge | before the match |
| Read the match | reading, composure under pressure | during the match, in L0's bench: when he reacts (decision Y) |
| Correct on the fly | tactical knowledge, adaptability, risk propensity | during the match: what he changes |
| Talk to the team | charisma, clarity, composure under pressure | before, during, after the match, during the week |
| Talk to the individual | empathy, clarity, charisma | talks, telling-offs |
| Explain the tactics | clarity, tactical knowledge | the tactical meeting |

**Momentary states:** pressure (the table, the score, recent results), trust. In L1 they are seen in plane B from the choices (more cautious, more nervous); in L2 club pressure is added.

Opposing coaches' characteristics are seen as estimates, derived from how they made their teams play: a coach's style is recognised from his matches.

## What he knows: the estimates

- **His own players:** tight estimates, because he trains them every day.
- **The opponent's game:** tight estimate. Formation, block, width, transitions, who touches the most balls, where his dangers come from: derived from the events of matches the opponent has already played, which the game keeps for everyone (plane B). How tight it is is decided by opponent analysis.
- **Opponent players' characteristics:** broad estimates, from results and statistics. L2's scouts serve the market, not match preparation.

None of these estimates reads plane A (ADR-003).

## The match plan

Every coach prepares the match on the opponent; adaptability decides how far he moves from his idea.

- **The countermeasures are those of modern football:** doubling up on the star, preventive attention from whoever is near her, pressure on whoever passes her the ball, the block that removes the space from which the opponent is dangerous. Man marking is a rare choice, of a coach who has it in his idea.
- **Only instructions the engine can execute** (ADR-059 §6). If a new one is needed, it is born in L0 with its ADR and its `SIM_VERSION`, then the plan uses it.
- **The cost is caused:** a double-up leaves someone else free, a high line leaves space behind (ADR-059 §5). No assigned bonus or penalty.

## The free board (decision AL)

The coach's choices are as free as possible. The coach **draws**, he does not choose from a menu: a 4-3-3 is a saved drawing with a name, like "my three-man build-up". Every element is geometry or a choice the player reads, and each follows it with his discipline and his reading (ADR-059 §3-4); costs are caused, never assigned (ADR-059 §5).

**Today the engine knows one formation only:** the 4-4-2 grid in `shape.rs`, to which every other formation falls back. In L0, in decision T's list, the fixed grid gives way to free drawings: each player has his point in the block (depth and width, the representation the engine already uses), and the engine reads it per phase.

**What can be told to the team:**

1. **Free positions per phase.** The phases are three: with the ball, without the ball, in transition. Only the first two are drawn, and they are mandatory; optional, a drawing per third of the pitch (build-up, development, final third; without the ball: high press, medium block, low defence), and the engine moves from one to the other continuously according to where the ball is. Asymmetric shapes allowed (3-2-5 in possession and 4-4-2 without, the full-back coming inside).
2. **Each player's responsibilities,** within each drawing: each has his tasks in that phase (who comes out pressing and who covers, who stays in preventive defence, who attacks depth and who comes towards the ball, who follows whom on set pieces). That is the modern way of giving a role: not a name, but what he does in each phase.
3. **The block with continuous values:** the line's height, the width, the distance between departments, in metres (today three notches: high, medium, low).
4. **The pressing:** where it starts, what triggers it (the back-pass, the miscontrol, the ball to the full-back), who comes out first and who covers, whether you push the opponent towards the flank or towards the centre.
5. **The marking:** zonal, man or mixed, per phase and per set piece, with the precise opponent.
6. **Build-up and tempo:** the goalkeeper short or long, how much risk in the pass, the tempo.
7. **Movements and rotations:** attacking depth, coming towards the ball, overlapping, staying wide, moving inside; two players swapping places during the action; changing the board during the match (decision AG).
8. **Preventive defence:** how many stay behind the ball when attacking, and where.
9. **Transitions are not drawn: they are chosen.** Ball lost: counter-press, reorganise, drop; ball recovered: break or keep the ball (ADR-059 §6); with how many seconds of counter-press and who does it. A base choice before the match, which the coach changes with the match's phases, when he reads them.
10. **Drawn set pieces:** positions, runs and takers for corners, free kicks and throw-ins, in attack and defence, saved as routines.
11. **Management:** wasting time, the tempo at the end of the match.

**Freedom includes error.** An absurd tactic (ten men in attack) can be done; consequences arrive on their own, and the engine tells them. In L2 the staff points it out beforehand.

**Actor coaches use the same board:** their idea of the game is a drawing, taken from the average positions per phase of real teams in the reference season (grade 2).

**Tactics are data:** text files, saved, loaded and exchanged like packs (decision AD, point 9). A new board verb is born in L0 with its ADR.

## The talks (decision AM)

The same rule as tactics: whoever speaks freely chooses what to say, whoever listens reads it with his characteristics. No dice, no "+5 morale".

**Explaining the plan.** A tactic works if the team understands it. The **tactical meeting** is a session of the week in `ds-week` (video on the opponent, explanation of the match plan), with its mental load. **Understanding of the plan** is a state of each player: it grows with meetings, with on-pitch rehearsals and with matches played that way, according to his reading of the game and the "explain the tactics" ability of whoever explains it. In the match, whoever understood little performs worse and whoever understood well applies it even when the situation complicates: from his scene, not from an added number.

**The talk is composed in pieces** (more manageable than free text, which would have to be interpreted and would break determinism or deceive):

- **to whom:** the team, a department, a player;
- **when:** before the match, at half-time, after, during the week, in a private talk;
- **what:** praise, request, calm, stimulus, criticism, a tactical reminder, a promise;
- **about what:** a true fact (his mistake, his goal, the opponent, the table);
- **how:** calm, firm, harsh.

**Whoever receives it reads it as an actor:** with his psychological characteristics (sensitivity, ego, professionalism) and his states (trust, morale, nerves). The effect is on psychological states, which are seen from signs in plane B. Twin test: the same talk to two players identical except for sensitivity, two different reactions.

**Credibility.** The player lived the match and knows what happened: praise after a horrible match is worth nothing, an unkept promise weighs on the next one. Every player has a **relationship with his coach**, a state built only from facts: promises kept or not, consistency between words and what happens. For the human player, who has no characteristics, the strength of talks is this history; for actor coaches their communication is added.

**L1's promises** are those L1 can verify: minutes and the starting place. Those about the market and the contract arrive with L2.

**Half-time and shouts from the bench** are during the match: engine inputs with their tick, like instructions (ADR-059), read by L0's psychology plugin. They go into L0, in decision T's list, with an addition to ADR-059. Talks outside the match are L1's.

## What a modern coach does, in addition (decision AO)

Expanding the examples (decision AN):

1. **Intensity in challenges:** how hard to go in, before even where to press; more balls recovered, more fouls and cards, and the consequence is decided by the referee.
2. **Studying the referee:** L0's referee has his characteristics; opponent analysis estimates them from his matches (plane B), and the match plan takes them into account.
3. **The opponent's weak side:** press from the side of his weak foot, attack the slower full-back; the estimate of the opponent's game becomes an instruction.
4. **Water breaks,** where the rules provide for them: a moment to talk to the team, like a small half-time (in L0, with the interval).
5. **Modern substitution rules** (five in three windows plus half-time, the concussion substitution where the competition adopts it), as modular rules with their season of validity.
6. **End-of-match penalties:** the coach chooses the order of takers; analysis tells the goalkeeper where opposing takers usually shoot.
7. **The group of leaders:** the captain and the senior players, with their psychological characteristics, move teammates' states, on the pitch and in the dressing room: contagion between actors, not a bonus.
8. **Familiarity with the drawing:** a tactic used a long time becomes automatic, a new drawing starts from low understanding (extends plan understanding, decision AM).
9. **"If, then" plans:** before the match the coach prepares scenarios (down after 60', in ten, winning at 80'); they trigger on their own when the condition occurs, as instructions with their tick, and only if he prepared them: otherwise he decides live. Determinism remains: the condition decides.
10. **Internal discipline:** the punitive bench exists in L1, as a choice weighing on the relationship with the coach; fines and exclusions from the squad touch contracts and the club, and are L2.

## The channels from the bench (decision AP)

How what the coach decides reaches the pitch. It replaces ADR-059 §2 ("applies to everyone from the next tick") with a new ADR, in L0.

| Channel | What it carries | Who receives it |
|---|---|---|
| **The voice** | Short messages: "get up!", "tighten!", a name | The whole team, immediately |
| **The gesture** | Simple, precise messages: raise or lower the line, widen or narrow, press or wait, slow down or accelerate, fingers for the formation, the opponent to follow, concentration | Whoever looks at the bench (gaze and perception in L0); the others from a teammate |
| **The teammate who repeats** | What he received | The captain or the neighbour passes it on, with his reading of the game |
| **The substitution coming on** | Even a complex message | Whoever comes on carries it to those around him |
| **The note** | Anything, even a new drawing | Passed at a stoppage of play, through a player |
| **Pauses** (injury, water break, half-time) | Everything | Whoever approaches the bench |

- **No volume and no distance** (maintainer): the voice does not get lost in the stadium noise nor with distance, because that would be frustrating. The limit of the channels is how complex a message is, not how far away whoever must hear it is.
- **Prepared signals:** during the week the team rehearses the "if, then" plans and learns a signal for each; in the match a gesture triggers a whole plan. The gesture is simple, the content complex. Whoever did not learn the signal does not understand it: plan understanding says so.
- **The coach sent off:** since 2019 coaches get cards; if he is sent off, the bench passes to the assistant, with his characteristics, and the channels change as the rules say. The technical area (where you speak from) is a rule, as data.
- **Psychological messages** (encouraging, calming, telling off) pass through the same channels as talks (decision AM).
- **In the GUI** the manager does not mime a gesture: he gives the instruction, and the game chooses the channel from its complexity and where the players are; the manager sees who received it and who did not (highlighted dots on the board), and can choose the channel himself ("send the note with Rossi").

## The board changes during the match (decision AG)

Everything the coach draws and chooses before the match he can change during it: positions of every phase, each one's responsibilities, the block, the pressing, the marking, the transitions, the set pieces. There is no separate list of "tactical changes": during the match there is the same board, with the same freedoms. Every change is an instruction with its tick (ADR-059 §1), reaching the players through the bench's channels (decision AP).

Swapping positions (inverting the wings, moving a midfielder to full-back) is a case, not a function: two dots moving on the board. Consequences come from the player: the right-footer on the left comes inside to shoot, the full-back on the wrong side crosses with his weak foot. No effect to invent.

It goes into L0, in decision T's list, together with the free drawings (decision AL): the engine reads the board, the starting one and every modification. Twin test: the same match with the wings inverted at minute 30, and from there each shoots and crosses with the foot he has.

## How he chooses, without dice

- **The eleven:** for each place in the plan, the player with the best estimate for that place weighted by his state that day (freshness, condition, match rhythm, the week's load). The "choose the eleven" ability decides how much the state weighs against the hierarchy.
- **All else equal, whoever played less recently plays.** It is a real-football criterion, not a draw, and rotation arises on its own.
- **The same world, the same date and the same estimates give the same formation.**

## When he chooses

The formation is announced at a moment of the day, before kick-off, with the rules' lead time, with the `LineupAnnounced` event. Until that hour the manager changes it; if a player gets hurt in training before the announcement, the coach takes it into account.

## The manager and the assistant's proposal

When the manager opens the formation he finds **the assistant's proposal**: what an assistant with the club coach's characteristics would choose, written as such. The assistant is an actor like the others, with his own tree. The manager changes it as he wants; an "as last time" button brings back the previous match's formation. The manager's choices enter as dated inputs (ADR-060). In L2 the assistant becomes a staff person, with his characteristics; the mechanism stays this. It is also how someone playing on the phone avoids redoing the formation every week.

## To be tested, in modules

All this is written now and tested by playing: what makes no sense in the test is changed (complete first, then perfect, decision M). For that reason every piece is in a module with its tier (decision X), and switching it off breaks nothing:

| Piece | Tier | If switched off |
|---|---|---|
| The free board, changeable during the match | core | — |
| The channels from the bench | recommended | every instruction reaches everyone from the next tick, as today's ADR-059 §2 |
| The "if, then" plans and prepared signals | recommended | everything is decided live |
| Talks and credibility | recommended | no talks; the relationship with the coach stays neutral |
| The tactical meeting and plan understanding | recommended | everyone understands the plan fully |
| The group of leaders | recommended, inside psychology | no contagion between teammates |
| Studying the referee and the penalty takers | optional, inside analysis | the match plan does not take them into account |

The tiers are a first proposal: they are moved after the tests, like the pieces.

## The rules that are not violated

No suspended, injured or unlisted player. The squad list is fixed at the start of the season and updated at every transfer window ([`L1-MARKET.md`](L1-MARKET.md)), with the list's rules as modular data.

## The tests

- **Twins:** two squads identical except one tired player, and the coach chooses the other; the same coach against a stronger and a weaker opponent, and the block moves as his adaptability says; two coaches identical except opponent analysis, and the first's match plan hits the opponent's real danger more often.
- **Determinism:** the same world gives the same formation and the same plan.
- **The rules:** no formation with a suspended, injured or unlisted player; bench and substitutions as the season's rules say.
- **Calibration (grade 2, on held-out data):** the distribution of formations, block heights and rotation in the busy weeks of the simulated league against the real ones.

## The role: the maintainer's answers (decision AJ, 16 November 2026)

1. **One place only, but whoever is above can take whoever is below's place.** The human player holds one place; roles have a hierarchy (declared in the role sheets), and whoever is higher can take over a choice of a role below him: the president imposing a signing on the sporting director, the technical director sitting on the bench after a sacking. It applies to the human and to actors. Consequences are caused, not assigned: whoever sees a choice taken away reads it with his characteristics (trust, the relationship with whoever overrode him).
2. **The career with job offers.** During the career offers arrive from other clubs, even for roles different from yours. They are made by those clubs' actor executives, with their characteristics, reading your history: the results and choices you made, as anyone sees them (plane B). It needs the club as actors: L2.
3. **The rest later.** The human assistant, the other playable places and the hierarchy that takes over arrive with the plugins that have their own choices. In L1 the mechanism remains: every choice declares its role from day one.

## The playable careers (decision AK)

Every role becomes playable when the choices belonging to it exist. The three poles of a real club: the pitch, the market, the money.

| When | Playable role | Why then |
|---|---|---|
| L1 | Coach | L1's choices are his: formation, plan, training |
| L1 | Sporting director | The market is in L1 (decision AR): signings, sales, contracts, renewals |
| L2 | President | The club and the full balance sheet arrive: appointments and sackings, the hierarchy that takes over, job offers |
| L2 (0.4), as modules | Head of scouting, head of the youth academy, youth coach, youth scout (decision AU) | Each place is a module with its choices and its GUI |
| After 3D, as a module | Footballer, with a gamepad or keyboard during the match (decision BI) | The footballer has characteristics, unlike the other human places |
| Later, one module at a time (also by modders) | Assistant, technical director, CEO, coach, goalkeeping coach, analyst, team manager | Roles in data, added without touching the core |

## Outside L1

Sacking and changing coach (they come from the club, L2); staff as people (L2); scouts for the market (L2).
