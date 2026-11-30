# ADR-127 — The coach changes what he sees

- **Status:** Accepted (delegated, 2026-11-30) — to be reviewed by the maintainer
- **Date:** 2026-11-30
- **Decision:** DD-126, from decision BM (`context/plans/L1-COACH-STUDY.md` §7 ring 5, §2.5) and decision Y (DD-7)
- **Depends on:** ADR-035 (no die), ADR-059 (the coach speaks during the match), ADR-062 (what the eye tells apart), ADR-112 (the vault stays shut), ADR-114 (the coach's roots)

## Context

The AI coach already changes men during the match (`bench.rs`, `coach_reads`): at the minute the real coaches made that change with that score (`balance/coach.json`, grade 2), he takes off the most tired outfield man, an attacker on when losing, a defender when winning. Two things the study asks for (§2.5) are missing. He reads every man's **true** fatigue, as no coach can: what he has is what he sees from the bench, as good as his reading of the game. And he does not see the **yellow card**, which real coaches weigh when they choose whom to take off. The match does not even know who the coach is: a squad carries only `coach_reacts`.

## LUNA

The finger is the minute and the man of the substitution. The moon is a coach looking at his eleven and seeing who is spent and who is at risk, as well as his eye allows.

## Real match

- **How the actors recognise it:** the coach takes off the man he sees struggling, or the one on a yellow before he gets a second; a sharp coach spots the tired man earlier and more surely than a poor one.
- **What it depends on:** the score and the clock (already there), what he sees of his men's fatigue, the cards.
- **Who produces it:** the coach, through his roots (ADR-114), never the true state of the body.
- **Sources:** Del Corral et al. 2008 and Gómez, Lago-Peñas & Owen 2016 for the timing by score (already the table, `coach.json`); Bradley et al. for the fresh legs of who comes on (the body gives it). The timing stays the check (grade 2), not the rule.

## Decision

1. **The squad carries its coach** (`Squad.coach: Option<PlayerId>`), set by the season from the club's coach (`ds-matchday`). A squad with no coach (a friendly built by hand) keeps today's reading exactly.
2. **He sees fatigue as his reading allows.** A new root `coach_reading` in `[0, 1)`, in the vault like the others (ADR-112): a man's fatigue as the coach reads it is the true value rounded to the steps his eye tells apart, from two steps (fresh, spent) with no reading to the true value as reading tends to 1. The rounding is the same form as the eye threshold of ADR-062: no die, the same coach sees the same thing in the same scene. The vault gives the read value; the bench never sees the true one.
3. **He sees the yellow card.** Between two men he reads as equally tired, the one on a yellow goes off first; then the order of today. No weight, no new number: the card breaks a tie the coach's eye left.
4. **The moment stays the real coaches' minute** (`coach.json`, grade 2). Moving it by his roots (reading, risk) needs a source for the size of the move and waits for it (next ring of this ADR).
5. **Nothing changes in a friendly without a coach**: golden L0 stays; the season's matches change.

## Twins (the puppet test)

- The same eleven at the same minute and score, two coaches differing only in `coach_reading`: the sharp one takes off the truly most tired man; the poor one can take off another man whose fatigue he reads the same.
- The same scene with two men equally tired to his eye, one on a yellow: the booked man goes off.
- A squad without a coach: the same change as before this ADR.

## Consequences

- The season's substitutions gain their causes as a coach sees them; a poor reader keeps a spent man on longer, and that shows in the match.
- Open: the moment moved by the roots (with its source), the substitution to protect a lead or chase a game beyond the role swap, and the half-time talk (AM).
