# ADR-099 — Recognition closes OI-96 (DD-41)

- **Status:** Accepted (delegated, 2026-11-21) — Form B chosen and §4 confirmed by the maintainer on 21 nov; to be reviewed by the maintainer
- **Date:** 2026-11-21
- **Decision:** DD-41
- **Closes:** OI-96 (the third term of latency, `plausible_options`)
- **Amends:** ADR-047 §2 and §5 (the form of recognition is decided; here the implementation hole is closed); ADR-044 §6 (the chain's duration lives in the *perceived* relationship)
- **Depends on:** ADR-035 (no dice), ADR-039 (read/choose/contact/band), ADR-043 (the actor decides), ADR-044 (the chain), ADR-047 (the choice is recognition), ADR-062 (perception is not exact), ADR-059 (the coach's intention), `BEHAVIOURS.md` 83-91 (first man instinct, second man reading)

## Context

In the list of phases in which the player acts (reconstructed on 21 November from the two filters), the real chain is:

    Reads → body moves → perception → recognition → choice → time → execution

Recognition was not a phase: `choose_off_ball` (`ds-orchestrator/src/offball.rs:240`) always offers all the options, and `latency.rs:21-26` declares that a third term of latency (`plausible_options`) cannot be written without duplicating the plausibility of the choose or without circularity — OI-96 has remained open since SIM 31.

The distinction is not a new weight. The maintainer explicitly chose **form B** (21 November): the +1 tick goes on the **availability of the phrase in the read**, not on an execution delay after the argmax (form A, rejected because ADR-044 §6 forbids it and makes it circular). The act remains chosen by the player; the thought phrase becomes available one tick later.

Two further defects emerged from the same verification, with the same two filters:

- `latency_scene` (`thought.rs:1149`) calculated `crowding` and `nearest_threat` from **true positions** (`self.spatial`), while the actor's scene is filtered with `as_seen_by` (`:144`). The duration of the chain depended on an opponent the player does not perceive.
- `pick_from_space` (`thought.rs:973`) elected as actor the player in possession **closest to the ball**, and immediately afterwards `decide()` checked `carrier() == attacker` (`:53`). The selector by distance is a leftover of the old model: in the ticks where the carrier is not the nearest, nobody decided.

The **finger** is the tick, the available phrase, the perceived position, the carrier's id. **LUNA** is the same player: he reads with his own eyes, recognises with his own background, chooses among what he has in hand and executes with his own body. What changes is the *how* and the *when* of the chain, not the act's label, not the physics, not the Law.

## Decision

### 1. Recognition is a phase, not a term

The read produces the **available** phrases, the choose picks among them (ADR-047 §2). No "instinct" weight is added and no new list of thought acts is written: the boundary is already `BEHAVIOURS.md:83-91` and `game_reading` says how many phrases the player recognises (ADR-047:47).

- **Instinctive phrase** (first man: `rank(0)`, nearest loose ball, challenge within reach): available in the tick in which the scene shows it.
- **Thought phrase** (second man: the `rank(1)` terms — doubling up, second man on the loose ball): available one tick after the scene showed it.

The +1 is in availability, therefore before the argmax. There is no `plausible_options` in the latency formula: OI-96 closes by moving the counting of options from the chain's time to recognition, where ADR-047 puts it. No new number, no dice.

### 2. The duration is read from what the player perceives

`latency_scene` uses `self.perceived(actor, opp)` instead of `self.spatial.agent(opp)`. An opponent outside the cone, never seen, does not slow the chain: duration is a relationship (ADR-044 §6) and the relationship is the perceived one (ADR-062). It is one line, not a change of doctrine.

### 3. The actor is whoever has the ball

`pick_from_space` is deleted. `decide()` takes `self.spatial.carrier()`: who has the ball is a physical fact, not a role assigned by the engine by distance. The `defender` remains only in the `ChosenAction::Duel` branch, currently unreachable (`build_choice` does not emit Duel): when Plan E reactivates it, it must be taken from the opponents the carrier *perceives*, not from true positions. `nearest_in_squad` remains as a helper of the Law (`set_pieces.rs:257`) and of coverage (`thought.rs:1222`).

### 4. Plumbing (implementation choice, not model choice)

Recognition lives in the orchestrator, which is the actor's read; the engine remains application (ADR-041). The orchestrator returns to the engine the tick in which the phrase became available; the engine writes it in `offball_due`. The engine values and chooses nothing. **Confirmed by the maintainer on 2026-11-21.**

### 5. The still carrier does not wait for the old clock

From the 2.5D (seed 42) the maintainer saw the carrier stop. The **finger**: a receiver with the ball at his feet, zero velocity and `carry_target = None` stayed still until the `latencies` of his previous possession expired. **LUNA**: it is the same player who already has the ball and has nothing to execute; the old timer is not one of his readings. If he is still and has no destination, he reads once immediately; then his choice (even `Hold`) stays valid for all of his decision time. A moving carrier keeps his own rhythm: his speed is not changed, nor is the choice of someone running anticipated. On the same seed the stoppage windows drop from 83/1132 ticks to 39/519; `no_match_diverges` stays green (resetting early for everyone gave 23 goals on seed 4 and is rejected).

## The two filters

| | Real match (D6, actors) | LUNA |
|---|---|---|
| Recognition | It is seen as the second man's hesitation: the first acts, the second thinks about it. Not as a different weight on the choice. | It is the same player with his history: his background decides *what he has in hand*, not *what he chooses*. |
| Perceived latency | A player pressed by a man outside his cone does not hesitate. | The finger is the extra tick; LUNA is the same player who cannot measure a threat he has not seen. |
| Actor | The fan sees the carrier decide, not a referee appointing the nearest. | The finger is a distance and an id; LUNA is the carrier who decides, with no alternatives taken away. |

No filter judges the crate layout (NOTE §9): the three points do not shift responsibilities, they remove a selector and correct a measure.

## Verification on the real match

Three twins, one per point:

1. **Availability**: same scene, same phrase; instantaneous for the first man, available at tick+1 for the second. No second jump after the argmax.
2. **Perceived latency**: same carrier, seen opponent against never-seen opponent → different latency.
3. **Actor = carrier**: nearest carrier against non-nearest carrier → he decides anyway.

`SIM_VERSION` 183 → 184; golden and seeds regenerated (cup 117 → 45, draw 44 → 44, decisive 42 → 42, shoot-out 117 → 45); `the_match_never_freezes` reassessed and green. `ds-reference compare --seeds 42..51`: goals 11.30 → 12.80, shots 47.60 → 49.20, on target 21.50 → 20.90, passes 1384.00 → 1526.10 — chaotic variation, not tuned. TUI seed 42 and 2.5D run with the maintainer.

## Consequences

- OI-96 closed: latency remains `base × bias(decision_making) × scene(crowding, threat)`; the third term does not enter because its content is now a phase of the read.
- No new behavioural latent, no new number in `balance/`, no list of thought acts.
- The test `the_match_never_freezes` and the golden must be reassessed after regeneration: removing the distance selector can change the moment of the restart.
- To be done separately, **after** this work site: D5, the `Threats` of `TeamView::threats` (`state.rs:547`) calculated by the orchestrator, so that the values the actor weighs are his own. It changes values per player: separate SIM bump.

## Rejected

- **Form A** (+1 after the argmax): ADR-044 §6 forbids it and `latency.rs:21-26` declares it circular.
- **An "instinct" weight**: ADR-031 forbids the third term; `instinct(0.5, 0.5, 0)` already guarantees presence.
- **A list of thought acts**: the boundary is `BEHAVIOURS.md:83-91`, not a new catalogue.
- **A `plausible_options` in the formula**: it duplicates the choose's plausibility (D7) and makes latency depend on the outcome of the choice.
- **Keeping `pick_from_space` as a safeguard**: the gate `carrier() == attacker` makes it useless in every case except the one where it blocks the carrier.

## Dated notes

- **2026-11-21.** Written after the list in real order and the two-filter harmonisation approved by the maintainer. The three code points were read before drafting (ADR-026). The changes to `latency_scene` and `decide()` are applied and compile; golden, seeds and SIM bump follow the closing of the work site.
- **2026-11-21 (late).** §4 confirmed; form B implemented with recognition state in `GroundTruth` and twin `the_second_man_gets_the_phrase_one_tick_later`. §5 added after the observation from the 2.5D; twin `a_new_carrier_decides_without_waiting_for_the_old_clock`, with a check that `Hold` is not undone. GUI recompiled with the arrow gaze indicator.
- **2026-11-21 (closing).** SIM bump 184, golden and seeds regenerated, cleanup of code and documentation redundancies; ADR-071 §5 amended with the note on moving `choose_closed_place` to `ds-orchestrator/src/offball.rs`. `choose_closed_place` remains an orchestrator rule, no behaviour changed.
