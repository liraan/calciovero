# ADR-090 — Whoever contests runs as in a real match, not at full speed (DD-30)

- **Status:** Accepted (2026-11-21)
- **Date:** 2026-11-21
- **Decision:** DD-30
- **Amends:** ADR-089 (DD-29, SIM 174: braking also applies to the carrier)
- **Depends on:** ADR-035 (no dice), ADR-051 (the scene read), ADR-054 (the contact is not visible)

## Context

The maintainer, watching the real match in the 2.5D, observes: "players almost never run at their maximum speed", and asks: "if there are statistics to that effect, implement them". *[translated]* The statistic exists, declared:
`L0-match/balance/fatigue.json` `match_profile` is a distribution
of speed (cm/tick) → share of time: 15 cm/tick for 60%, 35 for 25%, 50
for 13%, 75 for 2%. Until now it only served to derive fatigue; the speed
of whoever contests a ball stayed `top_s`, the player's maximum.

On seed 42's real match (SIM 174), over 3775 samples of stationary ball and
nearly stationary player, 13 (0.3%) ran beyond 60 cm/tick, with a peak of
90 cm/tick: more than the declared maximum of 75 cm/tick. The 90 was
`effort_ref_cm_per_tick`, the reference for full effort, not a speed ever seen in the match.

## LUNA

The finger: the distance from the ball, `top_s`, the stride, the tick, the
75 cm/tick peak of the declared profile and the 90 cm/tick reference.

LUNA: the same player, with his own maximum speed, his own
reactivity and his own reading of the scene. His act is not changed
(he still goes to take the ball), nor who takes it, nor the way he reads the
contact: only the speed he almost never keeps in a real match is taken away. The
share is a ratio, not an absolute number, so it stays different for
every player: agency is in how he executes, not in which gesture.

## Decision

1. **The share is derived from the declared datum.** `FatigueBalance::load()` computes
   `contest_pace_share = max(match_profile speed) / effort_ref_cm_per_tick`,
   clamped to `[0, 1]`. With the declared numbers it is 75/90 = 0.833. No new number,
   no invented datum.
2. **It applies only to contests.** In `spatial::move_agents`, `contests` branch,
   `contest_top = top_s * contest_pace_share`. Both the simple case and the
   braking of ADR-088/089 (restarts and carrier with expired touch) use
   `contest_top`. Whoever occupies his own space (`in_time`) and whoever carries the
   ball (`carrying`) stay unchanged.
3. **The puppet twin holds.** At the same scene the player chooses the
   same act and the same winner of the ball; only the speed of
   arrival changes. The guard `a_contest_runs_at_the_real_match_sprint_share`
   measures space per tick and failed before the fix (95 cm/tick against an
   upper limit of 80 cm/tick).

## Verification on the real match

Comparison of seed 42, SIM 174 → SIM 175, on the same samples: peak 90 → 74
cm/tick (under the declared maximum 75), cases beyond 60 cm/tick 13 → 7
(0.3% → 0.1%). The player stays identifiable by slot and by act; no
choice event changes because of the share. The cap excludes whoever is `sent`
to a throw-in spot: he positions himself, he does not contest; applying it there
also stopped the kicker at 97 cm from the spot (outside the 90 cm of `at_ball`), with the
ball dead for 1510 ticks on seed 42 against the threshold of 1212. Goldens regenerated
with `SIM_VERSION = 175`.

## Rejected

- **The profile's mean (25.75 cm/tick):** it would bring all challenges to one
  pace, cancelling the run the real match shows 2% of the time and the
  difference between players.
- **An absolute cap of 75 cm/tick:** `top_s` is per sub-step and depends on the
  player; a fixed number flattens identities.
- **Lowering `effort_ref_cm_per_tick`:** it is the declared reference of
  effort, not a match measurement; changing it would alter fatigue too.

## Consequences

`SIM_VERSION` 175, goldens and test seeds updated; the structure of the rules
of the game stays in `plugins/referee.rs` (see DD-31), with no change of
behaviour from that side.
