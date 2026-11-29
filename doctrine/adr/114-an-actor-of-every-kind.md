# ADR-114 — An actor of every kind, roles as data: the coach chooses the eleven (DD-66)

- **Status:** Accepted (delegated, 2026-11-24); amended by the maintainer on 2026-11-24 (decision BM, §7)
- **Date:** 2026-11-24
- **Decision:** DD-66
- **Implements:** `context/plans/L1-COACH.md` ("An actor like the players", "The human player chooses his role", "How he chooses, without dice"); decisions AH, AI; `L1.md` step 5, first ring
- **Depends on:** ADR-003 (plane A), ADR-035 (no dice), ADR-041, ADR-043 (the actor's choice), ADR-057 (estimates), ADR-059 (instructions), ADR-108 (the mate known as far as he is trusted), ADR-112 (the vault stays shut), ADR-113 (the season contract)

## The problem

At step 4 every team takes the pitch with the top of the squad by role: nobody chooses. L1 wants every club to choose eleven and a plan with its coach, and the coach to be an actor like the players (decision AH), in a place that one day the human player may take (decision AI).

## Decision

1. **An actor of every kind.** Player and coach (then staff and management, L2) are actors with the same door to the vault: their hidden characteristics live in `ds-db`, derived from the world seed and their identity (ADR-029); abilities are formulas (`ds-calculator`); the choice is made by the actor in `ds-orchestrator`, and no plugin reads a characteristic (ADR-112). A coach's identity lives in the vault's identity space, in a range of its own (`COACH_KEY_BASE + club`), until people share a common identity type.

2. **The coach's characteristics, first ring** (the tree of `L1-COACH.md`, grade 3 declared until they are born from the club level and real teams): game idea (the block's height, preferred width) and tactical mind (tactical knowledge). Derived by key in `[0, 1)`, like players' characteristics before profiles.

3. **The eleven, without dice.** For each position in the plan (today the roles of the 4-4-2) the coach chooses the player with the **best estimate for that role**, among those not yet chosen, in position order; ties go to the lowest identity (in a later ring: whoever has played least recently). Five on the bench, one per department, with the same criterion.
   - **Role adaptation** comes from the role profile (`balance/profiles.json`: mean and dispersion of each characteristic in that role): first how much he lacks relative to what the role asks, in dispersions (less is better), then how much he exceeds it. No new weight. The mean weighted by the profile was rejected: it rewarded the player strong in everything, and the first test put a midfielder in goal.
   - The coach's **estimate** of his players is tight (`L1-COACH.md`: he trains them every day) and preserves their order: in this ring it is adaptation itself. Tactical knowledge will weigh where the estimate is wide (opponents, the match plan, later rings); a linear form identical for all his players, like `0,5 + k(true − 0,5)`, would not change any choice, and is therefore not used here.

4. **The plan, first ring.** The block's height and width come from the coach's game idea (in three thirds: low, medium, high; narrow, normal, wide) and enter the match as ADR-059's instruction at tick 0, which the engine already reads. The formation stays the 4-4-2 until the free board (decision AL) exists.

5. **Roles are data** (decision AI). A role is a card: the choices that belong to it, what it sees and with what precision, whom it answers to. The first role is `coach`, to whom the eleven and the plan belong; every choice of every plugin declares the role it belongs to. The playable position in L1 is the coach: when the human player takes it, his choices enter as dated inputs (ADR-060) in place of the actor's; the deputy's proposal (`L1-COACH.md`) is the actor's own choice.

6. **`LineupAnnounced`.** The `ds-coach` plugin announces the formation at `BeforeMatches`, before Matchday (which depends on it): the identity of each position, the bench, the block and the width. Matchday reads it and plays it; without an announcement the match is not played and the season stops with an error that says so.

7. **Amendment (decision BM, maintainer, 2026-11-24; `L1-COACH-STUDY.md` §4.2).**
   - **The tie-break:** at equal estimate he chooses whoever played least recently (the day of the last formation that fielded him), then the lowest identity. With continuous estimates ties are rare: it matters especially when the estimate includes the day's state (rotation).
   - **The bench:** as many as the competition's rule allows (`nation.json`), up to as many as the engine knows how to field (`MAX_BENCH`, today 7); the surplus is declared. The first place is a goalkeeper; the others, rotating over the field roles, are the best remaining for each (not "one per department").
   - **The continuous block:** the block's height and width are continuous values on the free board (decision AL); until the engine's plan takes them continuous (an L0 change) they stay in three thirds, the continuous root.
   - **Rotation** (ring 2): the estimate for the role reads the morning's body as the engine will make it run (fatigue is the greater of carried fatigue and damage, top speed reduced by `v_max_factor` and brought back onto the `max_speed` scale), as the `coach_rotation` root says. The injury risk of close-loaded matches (Dupont et al. 2010) enters with the injury ADR.
   - **The roots:** the coach's dispositions (idea, adaptability, game reading, style with people, rotation, youth, risk) have no unit: they are world percentiles in `[0, 1)`, which is the form decision AE asks for the level; the tails are those of quantities with a unit (players), not of a percentile.

## With LUNA

Finger: an eleven and two instructions. LUNA: the men who take the pitch are the ones someone chose, with his way of seeing the game and his way of being wrong; one day that same choice will belong to the player.

## Rejected alternatives

- **A separate AI for the coach**, with its own rules: against AH, and a second choice model to keep consistent with the first.
- **The coach reading players' characteristics:** against ADR-003 and ADR-112; he chooses on estimates.
- **New weights for role adaptation:** role profiles already say what each role is strong at (A5-bis: no number chosen by looking at the effect).

## Consequences

- `ds-calculator`: role adaptation; `ds-orchestrator`: the coach's characteristics and his estimate, the choice of eleven and plan; `ds-db`: people's keys (the identity mapping is already there, ADR-113).
- The season golden changes (`SEASON_VERSION` 2); the match engine does not.
- Next rings: condition and rotation (with the body, step 6), the match plan against the opponent (from his matches), the formation (the board), penalty takers and set-piece takers.
