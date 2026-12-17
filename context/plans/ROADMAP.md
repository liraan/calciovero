# The roadmap to the end of the project, with its branches (2026-12-02)

**Who reads it, and when.** Every agent that resumes work on this repo reads this file **first**, before anything else (for the primary AI agent: `context/STATE.md` and `context/RULES.md`, "First thing"). It says **where the project goes, which step is next, and what to do at each fork**. It does not restate the plans: it points to them. When it and a plan disagree, the plan of the level wins for the content, `GAME.md` for the order, `context/STATE.md`/`context/RULES.md` for the rules; then this file is fixed.

**What "the end" is.** `GAME.md` defines it: the versions 0.1 → 0.2 → 0.3 → 0.4 → 1.0 → 1.1, each closed by its proof. This roadmap leads there. It is honest about its limit: **only the next phase is written as orders**; the later phases need designs that only the maintainer can decide, and this file says how to reach each design and what to do until it exists.

## The labels

- **[GO]** done without asking (work, review, merge, by the rules).
- **[ASK]** a question `Q-n` to the maintainer first (options A/B/C, one "Consigliata"); the work follows his answer.
- **[DESIGN]** a new design is needed: first a **design brief** (read-only: what the plans and ADRs already decide, the sources, two or three options with their trade-offs) in `context/plans/briefs/<topic>.md`, sends the maintainer the questions that decide it, one at a time, and writes **no code**. Claude Code turns the brief and the answers into a design and a plan.
- **[STOP]** the maintainer's alone (a release tag, a legal review, a choice of platform): note it and move on to the next item.

## How to walk it

Take the current phase; in it, the first item not done and not blocked: [GO] do it, [ASK] ask and meanwhile take the next, [DESIGN] write the brief and ask its questions, [STOP] note it. When every item is done, check the phase's gate; if its proof holds, write it in `STATE.md`, tell the maintainer, go to the next phase; if it fails, diagnose what fails, never move a number to pass it.

**Always, whatever the phase:** one change at a time; no number chosen by looking at a metric (A5-bis); no test made easier; no dice; a behaviour change carries its full kit (SIM or SEASON bump, CHANGELOG, goldens, twin, measure); the doctrine (ADRs, decisions) is changed only by the maintainer or through a delegated decision Claude Code takes and registers (DD).

## Phase 1 — close L0 (GAME.md step 3) ← **we are here**

The detailed work: [`2026-12-02-l0-work-plan.md`](2026-12-02-l0-work-plan.md), tracks 1-3 (A, then B, then the causes by priority).

**Branches:**
- if a metric is uncovered → a read-only diagnosis; if the cause is a bug → [GO] fix; if it is a mechanic or a number → [ASK]; never retouch a number.
- if a metric is not comparable (crosses, interceptions, the two stoppage times) → [GO] measure the engine with **the source's own definition, written down before measuring** (`context/STATE.md` and `context/RULES.md`, "How L0 is closed"); if the source's definition is unclear → [ASK].
- if a fix raises one metric and lowers another out of its range → keep it on its branch, [ASK].
- if the same metric resists three diagnosis-and-fix rounds → tell the maintainer the written cause and its OI; go on with the others.

**The fair comparison (maintainer, 2026-12-07).** The real numbers come from sides with a coach, an eleven and a shape; the closing measure therefore replays Serie A 2017-18 with the real fixtures, elevens and formation spells **imposed** from the data (DD?-D, option B: observed facts, not chosen by the coach AI). Building that replay is a Phase 1 item: [GO] for the data and the harness, [ASK] only where a source is unclear. The tactic is never a knob to reach a metric (A5-bis): what differs on the replay is the engine's, and it is fixed in the player.

**Gate (the proof):** 24 of 24 metrics inside the declared range (DD-121), measured on the 2017-18 replay (and `ds-reference 42..101` alongside, for continuity) and written in `L0-CALIBRATION.md`; the golden identical on glibc, musl and Windows; the match duration in `STATE.md`; a trial match prepared for the maintainer. Then [ASK]: "L0 è chiuso: vuoi provare la partita prima che passiamo a L1?" (A: sì, aspetto il tuo via / B: vai avanti, la provo dopo).

## Phase 2 — L1 complete and 0.1 (GAME.md steps 4-5; L1.md steps 5-10)

What is done and what is open: `L1.md` "Order of work" and `STATE.md` (the coach's rings, the body, discipline, the week, the agenda).

- **The coach's open rings** (the plan on the estimated opponent, substitutions from the coach's roots, the agenda's principles): [ASK] each (`L1-COACH.md`).
- **The body's injuries** (ADR-125): [STOP] until `muscle_limit` has its verified source; if a source is found by research → [ASK] to accept it.
- **Step 8, the week**: [GO] where `L1.md` says what closes it ("the Matchday sticky note shows the club's real sessions, and no characteristic changes").
- **Step 9, the whole pyramid** (second and third tier, play-offs, play-outs, the Coppa Italia, the generated promoted clubs, the season's transition): [DESIGN] for the real format as data (the regulations as sources), then [GO] one competition at a time. **Reminder to the maintainer at step 9:** the legal review of decisions F-K (decision Q) → [STOP], an a message to the maintainer.
- **Season realism** (decision Y, `season_realism` against 11 real seasons): diagnosis [GO]; its causes are mostly L0's (Phase 1).
- **Step 10, the season GUI and 0.1's frozen list** (`GAME.md` "0.1 · Season"): the screens through `ds-screens` [GO]; the look, each change shown to the maintainer with a screenshot; the GUI framework (egui stays the reference; Exact is an experiment) [STOP]; the reporting file and the local error log [GO]; binaries and the ARM64 golden in CI [GO].
- **The coach is judged here, not in L0** (maintainer, 2026-12-07): his choices (the eleven, the shape, the substitutions, the plan on the opponent) against the real seasons through `season_realism`; a fault of the engine must not pass for one of the coach, nor the other way round.
- **Gate:** ten seasons with the same hash, the real format, plugins off (`GAME.md` step 4); 0.1's list complete; the season played from the GUI; **a real season simulated with squad, tactic and coach** (the coach's AI choosing, measured by `season_realism`). Then [STOP]: the maintainer tags `v0.1` (an agent cannot push tags).

## Phase 3 — 0.2 · Market and bench (GAME.md step 6; L1.md steps 11-12)

- First the ADR amending ADR-060 (the market in the season) and the real rules of the list and the windows: [DESIGN] (`L1-MARKET.md`).
- Then contracts, treasury, windows, transfers, loans, the sporting director's place: [GO] one at a time, from the design. **A transfer changes a player's identity** (`club × 100 + number`): everything keyed by identity (the body, the knowledge of B) must follow him → in the market's design, [ASK] if not decided.
- The coach's recommended modules (channels, talks, "if, then" plans, the tactical meeting, leaders) and the press conferences: [DESIGN] each, then [GO], **each switchable without breaking the golden**.
- **Gate:** ten years of market with the same hash; each module on and off leaves the golden deterministic. Then [STOP] the tag.

## Phase 4 — 0.3 · Club, and 0.4 · Career (GAME.md steps 7-9; L2.md)

`L2.md` already writes its blocks with the maintainer's decisions (growth AS, academies AT/AV, staff AU, market AW, club AY, career BA, dressing room BB, facilities AZ, fans and press BC).

- Each block: [DESIGN] turning its section of `L2.md` into a design and a plan (what is decided is not asked again; only what is open), then [GO] item by item.
- **Growth** comes first (it reads B's knowledge store of Phase 1 and the training of the week): its calibration grade 2 on sourced age curves (decision AS) → the sources by a research order, accepted by [ASK].
- Real economic rules as data with their sources (decision AY): research [GO], acceptance [ASK].
- **Gates:** ten years of growth, market and accounts with the same hash (0.3); a ten-year career with the same hash and the module cost measured on a modest computer (0.4). [STOP] the tags.

## Phase 5 — 1.0 (GAME.md step 10; L3.md)

The editor built from the schema, packs, the importer, external plugins in WebAssembly, accessibility, the tutorial, the polish. Each section of `L3.md`: [DESIGN] then [GO]. The legal review of packs and importer: [STOP]. **Gate:** a value changed by the editor and an external package leave the match deterministic; the data round-trip; every screen from the keyboard and the screen reader. [STOP] the tag `v1.0`.

## Phase 6 — after 1.0

Android and 1.1 (fans and media), then 3D on desktop if Bevy is mature, then the player career (`GAME.md` steps 11 and "After"). [DESIGN] each, when 1.0 is out.

## Where the maintainer is needed (so he knows in advance)

| when | what | label |
|---|---|---|
| Phase 1 | the source of the debut age (B, item 007); fixes that are mechanics; the preventive marking; the trial match | ASK |
| Phase 2 | the coach's rings; the pyramid's format; the legal review F-K; the GUI framework; the `v0.1` tag | ASK / STOP |
| Phase 3 | the market's ADR; the coach's modules | DESIGN |
| Phase 4-5 | each L2/L3 block's open points; sources of age curves and economic rules; the legal review of packs | DESIGN / ASK / STOP |

## Keeping this file true

When a phase's gate is passed, or a plan changes the order, the agent that did it updates this file in the same commit as the bookmark (a line under the phase: "passed on <date>, <hash>"). The "we are here" marker moves with it.
