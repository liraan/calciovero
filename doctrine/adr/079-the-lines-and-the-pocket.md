# ADR-079 — The opponents' lines and the space between them (ADR-052 §3 and §5)

- **Status:** Accepted (delegated, 2026-11-19) — to be reviewed by the maintainer
- **Date:** 2026-11-19
- **Decision:** DD-20, from the language of modern football of ADR-052, `BEHAVIOURS.md` layer 2
- **Depends on:** ADR-039, ADR-040, ADR-051, ADR-052, ADR-071, ADR-075

## Context

The player read only one opponent line: the last one, and only so as not to
be caught offside. The language of ADR-052 and of the glossary
(`GLOSSARY.md` §0) says that professional men read the first pressing
line, the midfield line and the last, and the spaces between them: that is
where one receives turning, breaking a line. A forward pass was therefore valued
only for the distance and the chance quality of the space reached, not
for what it left behind.

## Decision

1. `ds_orchestrator::read::lines` reads the opponents' lines from the depth
   of the men the player sees (the goalkeeper excluded): within
   `same_line_cm` (`thought.json`) they are one line; if there are more than
   three units, the two closest become one. The order, in the attacking
   direction, is first pressing, midfield, last.
2. `lines_broken` counts the lines a pass crosses **towards the opponents'
   goal**: a backward pass breaks nothing. `line_break` makes
   it a factor of the value of the space reached (`line_break_milli`). It is the
   measure of ADR-052 §3: a line passed is a line the opponents
   must recover. No die, no weight per option kind.
3. The same factor applies to the place taken without the ball:
   `TeamView::mate_ball` applies it to `hold`, `offer` and `run`, and
   `choose_place` applies it to the spaces of his own zone. Among the depths
   it considers there are now also the midpoints between the opponents' lines,
   provided they are inside the role's zone: the discipline of ADR-071 §4 stays.
4. The half-space has no fixed bonus per corridor: it is the corridor
   where whoever has the role (mezzala, second striker) takes the space between the
   lines. A bonus for everyone would make the centre-back want to
   come out of the spinal column, which is not football.

## Consequences

- `SIM_VERSION` 162. Golden regenerated.
- The numbers in `thought.json` are declared, to be tuned at L3; what changes is the
  cause, not a shortcut per kind of play. `line_break_milli` is 60:
  at 70 the lone presser in ADR-050's scene became a line to
  break and progression under pressure weighed more, not less, breaking
  that older twin. At 60 both causes hold: pressure
  costs, the broken line pays.
- The lines are read once per scene, not once per pass candidate:
  the same datum, without repeated work.
- Measure over 60 seeds with the real-match filters: forward/lateral/backward
  passes 24/53/23% -> 27/50/23% (real 31/53/16%);
  ball in its own half 73.8% -> 71.0% (real 52.9%). The longest
  jumps of the legs are 0.0 per match (before 0.1).
- Twin tests in `ds-orchestrator::read` and in `ds-match::state`: the same
  step is worth more if it breaks a line; the same man takes the space between
  the lines only if the lines are there.
