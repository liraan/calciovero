# ADR-081 — The second man on every high ball (OI-102)

- **Status:** Accepted — DD-19, maintainer chose C on 2026-11-19
- **Date:** 2026-11-19 (accepted 2026-11-20, applied in SIM 164)
- **Decision:** which high balls a second man reads, and when
- **Depends on:** ADR-077, ADR-049, ADR-051
- **Supersedes:** nothing; it would amend ADR-077 §Decision

## Context

ADR-077 gave the second man (rank 1) a contest on a high ball, but its
implementation in SIM 160 restricted the reading to the **defending** side and
to a **pass in flight**. On 60 real-match-filtered seeds (42..101) at SIM 163
the engine still reports 10.82 aerial duels a match against 38.14 in Serie A
2017-18; the audit of SIM 149 found 66 aerial meetings a match, 61 won by one
man alone. The kicker's side stops reading its own lofted ball, and a
clearance, a header away or a loose ball never offers the second man at all.

An uncommitted trial extended the same perception-based rank test to every
high ball read by either side, including the fast recheck on the kick. It was
measured on the same 60 seeds: aerial duels 10.82 -> 12.12, goals 5.20 ->
4.52, shots 33.58 -> 31.75, but **still 6 of 22 metrics in band**. It also
removed every shot and cross by the two wide men in seeds 42..49 after the
30th minute, so the existing twin test `swapped_wide_men_strike_with_the_feet_they_have`
no longer has a sample. The trial was reverted; SIM 163 is intact.

## The model question

This is not a number to fit. It is a choice of what a player perceives:

1. **A — Kicker's side too, only aerial passes.** Remove ADR-077's
   `home != passing_home`, keep the pass-only trigger and the original
   recheck. Smallest change; leaves clearances and loose high balls to one
   man.
2. **B — Every high ball, both sides.** Treat the drop point of any ball a
   man sees coming down as contested by the first two men he sees near it,
   as in the trial. Explains the reference count better, but changes which
   side keeps the ball and starves the wide men of the sample that guards
   the foot decision (ADR-031).
3. **C — Every high ball, but the second man must reach it.** B with the
   reach test ADR-077 already states in words but the code never implemented:
   he goes only if his own pace can get him to the drop point before it
   arrives. No new parameter — the race already exists in `thought.rs` and
   `movement.json`. This may restore the attacking sample without weakening
   the duel.

## Recommendation (agent)

**C**, with a twin that proves the second man reaches a near ball and holds
for a far one, and an A/B on the same 60 seeds. If C still removes the foot
sample, the choice is whether the foot test should be moved to a scene the
behaviour still produces (not weakened) or whether the model is wrong.

The maintainer chose **C** on 2026-11-19. Applied in SIM 164.

## Consequences of acceptance

- `SIM_VERSION` bump, golden regenerated, `CHANGELOG-SIM` entry.
- ADR-077 §Decision amended; this ADR moves to Accepted with its DD trailer.
- `L0-CALIBRATION.md` table and the OI-102 row updated from the new measure.
- The foot test stays at the same seeds and the same assertion; if it fails,
  the cause is reported, not the assertion relaxed.

---

## DD-19 — Closure (2026-11-20)

- **Choice:** C. Every high ball, both sides; the second man goes only if he can
  reach it, with the run and the reading already in place. No new numbers.
- **Implementation:** `thought.rs` reads the drop point from both sides and the
  aerial `Target` carries the true rank (goalkeeper 0); `offball.rs` decides with the
  race on the player's pace. SIM 164, goldens regenerated.
- **Test:** twin `the_second_reaches_the_near_ball_and_holds_for_the_far_one`
  (near 300 cm -> `GoToBall`; far 8000 cm -> `Hold`); foot test
  `swapped_wide_men_strike_with_the_feet_they_have` preserved.
- **Outcome:** in the `L0-CALIBRATION.md` table, updated with the
  SIM 164 measure on the same 60 matches 42..101.
- **Interaction (SIM 165):** on its own, SIM 164 pushed ADR-070's pressing guarantee
  below the threshold (46 cm of average gap against the 50
  required by `more_pressing_closes_the_carrier_down`). The implementation
  of the ADR-071 amendment in SIM 165 restored it without weakening
  the assertion or shortening the twenty seeds of the test: the two causes are
  coupled in the golden 165.
