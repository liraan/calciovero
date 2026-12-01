# ADR-129 — The agenda: what to decide, what happened, when time stops

- **Status:** Accepted (delegated, 2026-12-01) — to be reviewed by the maintainer
- **Date:** 2026-12-01
- **Decision:** DD-129, from decision BM (`context/plans/L1-COACH-STUDY.md` §7 ring 7, §2.6 principles 1, 2 and 8)
- **Depends on:** ADR-060 (the human player's inputs), ADR-061 (one core, every screen), ADR-112 (the vault stays shut), ADR-125 (injuries), ADR-127 (what the coach sees)

## Context

The career (`ds-career`) already plays a season with the human player as one club's coach: the assistant proposes a line-up (`Career::proposal`), the human gives his own (`give_lineup`), the days run one at a time or to the next match. What it lacks is the flow of the week: what is waiting for him, what happened to his club, and when time should stop. The genre's usual answer is a mailbox that fills up; the study (`L1-COACH-STUDY.md` §2.6) proposes an agenda instead, with an assistant who proposes and explains, and time that stops only for what the player chose.

## LUNA

The finger is the list of messages. The moon is a coach who, each week, knows what he must decide and by when, and hears from his assistant what happened and why the assistant proposes what he proposes.

## Real match

- **How the actors recognise it:** the coach's week runs to the match; the line-up is decided before it, and the staff bring him the news that matters: who is injured, who is banned, the result.
- **What it depends on:** the club's own events, not the world's.
- **Who produces it:** the assistant and the staff, from what the club already knows (plane B).

## Decision

1. **The agenda is a view of the season's events** (plane B): `Career::agenda()` reads what is told and changes nothing; it reads no characteristic (ADR-112).
2. **Open decisions with their deadline** (principle 1): today one, the line-up of the next match, open until the human gives it, its deadline the match day. Others (the takers, the plan on the opponent, the market) join the same list when they exist.
3. **The assistant proposes, with the why** (principle 2): the line-up decision carries the assistant's proposal (the same as `Career::proposal`) and the men it leaves out, each with why (banned, injured, or rested after playing the last match) and how tired he looks this morning. The why is what the record says, not a judgement made up for it.
4. **The news of the club since its last match:** its result, its men's injuries (with the day they are back) and bans; told once, in the order told; the world's other news is not his agenda.
5. **Time stops where he chooses** (principle 8): `Career::run_until(StopOn)` lets the days run until a decision's deadline is the next day to play, or until news of a kind he chose to stop for. A decision left open is never passed over. The default stops for everything: nothing passes unseen unless he says so.
6. **No number is added:** no threshold of tiredness, no score of importance; what is shown is what is told.
7. **The GUI:** the agenda is the career's first screen (`tools/ds-gui-desktop`, the Android rooms), the same data on every screen (ADR-061). Its view follows this ADR in its own change.

## Twins (the puppet test)

- The same career before and after giving the line-up: the decision is open, then it is not.
- The same career run with nothing chosen: time stops on the line-up's deadline, the match unplayed; given the line-up and results chosen, it stops at the club's match, which is in the news.

## Consequences

- The career has a flow: decide, run, read what happened, decide again; no mailbox to empty.
- Each new decision of L1 (takers, plan, market) is a new kind of `Decision`, with its deadline and the assistant's proposal: the agenda grows with the game, not with messages.
- Open: the assistant's own declared style (principle 2's "his judgments can be verified afterwards"), the summary of skipped weeks for the simple version (principle 9), and the first-time explanations (principle 10).
