# ADR-080 — The dead ball and the kicker (ADR-052, `BEHAVIOURS.md` 25-26)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-21, from the language of modern football of ADR-052 and from the `BEHAVIOURS.md` catalogue
- **Depends on:** ADR-039, ADR-051, ADR-052, ADR-063, ADR-071, ADR-079

## Context

At restarts the player behaved as if the ball were still live: opponents pressed
the kicker and ran at the stationary ball, and the kicker was simply the nearest
man. Laws 13-17 say the opposite: until the kick is taken the ball is dead, opponents
must respect the distance and the side taking it chooses who has the
right foot. The `BEHAVIOURS.md` 25-26 plan says the kicker goes to it and
the others take their places. This was not a missing team tactic: what was missing
was a fact in each individual's perception and a choice of his own.

## Decision

1. `OffBallScene` has `dead_ball: bool`. `thought.rs` derives it from
   `self.restart_pass.is_some()`: it is what the player sees — the ball
   held for the kick — not a coach's order nor a rule that
   moves bodies.
2. With `dead_ball`, `choose_off_ball` no longer offers `Press`, `Challenge`,
   `Intercept` or `GoToBall`. `Mark`, `Cover` and `Hold` remain, with the usual saliences:
   each reads the dead ball with his own reading,
   his own discipline and his own understanding, not a common scheme. The fact
   is everyone's; the decision stays the individual's, as ADR-052 wants.
3. `restart_taker` chooses by role and by foot: goal kicks to the
   goalkeeper; throw-ins to the winger or full-back on the right side (the nearer
   of the two); corners and free kicks to the best foot among the outfield men
   within the declared radius; penalties to the best finisher;
   kick-off to the nearest. The choice goes through `set_piece_taker`, therefore
   through the candidate's qualities and his best foot, not chance and not
   a team list. The shootout stays as it was. No new numbers.
4. A header that sends the ball away from one's own goal has the same
   `retry_ticks` as a foot clearance: after the rebound off the body of
   whoever crossed it, the same defender cannot head it twice in
   a row. It is the same rule that applied to the first touch (SIM 135), applied
   to the gesture that had got round it.

## Consequences

- `SIM_VERSION` 163. The three goldens are regenerated.
- The twin in `ds-orchestrator::offball` puts the same man in front of the
  same ball: he presses and challenges with the ball live, holds his position with the ball dead
  even if the coach asks for pressure; it also holds for the loose ball.
  The test in `set_pieces` checks the goalkeeper, throw-ins from both sides, and
  corners/free kicks given to the best foot instead of the nearest.
- Measure over 60 seeds with the real-match filters (42-101): passes
  1282.9 -> 1250.1 per match (real 887.7); ground duels 179.5 -> 172.1
  (real 182.6); penalties 0.00 -> 0.02 (real 0.33); loose ball taken at once
  69.3% -> 69.1%. Goals rise 4.82 -> 5.20 (real 2.68): restarts without
  a challenge and a better foot create more attempts. This is an effect
  to tune at L3, not a reason to make the kicker press.
- The player does not become a script executor: even the choice of the
  kicker is born from his qualities and his foot, and the rest of the side
  keeps deciding with their own cognitive saliences.
- **2026-11-27 — SIM 226 (ADR-119):** T17 amends the first action of the
  throw-in kicker alone: it is a throw with the hands to a team-mate (Law 15), not a
  kick and not a shot at goal. The receiver's read and the kicker's choice
  stay those above; the direct goal from a throw becomes a goal-line exit
  for `out_of_play`. The other restarts and the indirect free kick do
  not change.
