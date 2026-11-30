# ADR-126 — The tackle moves the ball

- **Status:** Accepted (delegated, 2026-11-30) — recommendation approved by the maintainer on 30/11 (DD?-F → DD-125)
- **Date:** 2026-11-30
- **Decision:** DD-125
- **Amends:** ADR-042 §3 (the contact: its declared distance "no point of impact yet" for where the ball goes)
- **Depends on:** ADR-035 (no die), ADR-042 (the duel), ADR-052 (who gets there first), ADR-058 (the touch), ADR-062 (perception)

## Context

In the engine a ground tackle won hands the ball to the defender at his feet in the same tick (`duels.rs`, `challenge_carrier`: `winner == challenger` → `set_carrier`). Only the contact nobody wins (`loose`) moves the ball, away from the defender at 5 m/s (`loose_from_contact`, the Metrica median). Measured on the raw Wyscout Serie A 2017-18 (`tools/ds-reference/probes/wyscout_touchline.py`, `L0-CALIBRATION.md` "throw_ins ... where the ball goes out"): after a ground defending duel won, the next man on the ball is a teammate of the winner 53,1% of the time, the winner himself 37,4%, an opponent 9,2%. The engine gives the winner 100%. After a ground duel near the touchline the ball goes out often (a throw-in after 10,1% of the duel rows within 5 m of the line); in the engine almost never (0,05% of the duels).

## LUNA

The finger is the throw-in count and the possession count. The moon is the defender's foot meeting the ball: he does not take it out of the carrier's hands, he strikes it, and the ball goes where the contact sends it.

## Real match

- **How the actors recognise it:** the defender wins the ball and it runs to a mate, or he runs onto it, or it rolls out for a throw-in.
- **What it depends on:** the line of the defender's contact (where he came from, through the ball) and the speed of the contact.
- **Who produces it:** the two bodies at the contact, not a rule that the winner owns the ball.
- **Sources:** the raw Wyscout soccer-logs (Pappalardo et al. 2019, CC BY 4.0) for the check above; the Metrica Sports sample tracking for the speed of the ball after a challenge (already in `duel.json`, `loose_speed_cm_per_tick`).

## Decision

1. **A tackle won is a ball struck, not a ball handed over.** At the contact the defender's foot sends the ball along the line of his contact, from his body through the ball, at the contact's speed: the same line and the same sourced speed as the loose ball today (`loose_from_contact`, `loose_speed_cm_per_tick`). No new number.
2. **Who has it then is who gets there first** (ADR-052), the winner and his mates included, read as every loose ball is; he controls it with his own touch (ADR-058). The duel stays **won** in the record: the won contact is what the sources count (Wyscout's won tag is on the contact, not on the possession).
3. **The ball that crosses the line is out** like any other (Laws 9 and 15): no rule sends it out or keeps it in.
4. **What does not change:** the carrier who keeps the ball (he won the contact), the take-on, the jockey, the foul and the contact nobody wins.
5. **The real numbers are a check, never a target** (A5-bis): the 53/37/9 split and the exit rates by distance from the line are read after the change, to see the direction, not to tune it.

## Twins (the puppet test)

- The same won tackle, the same bodies and speeds: near the touchline with the defender coming from inside the ball goes out; in the middle of the pitch it stays in.
- The same won tackle with a mate of the winner on the line of the ball, and without: in the first the mate has it, in the second the winner runs onto it or loses it to whoever is nearer.
- The same scene played twice gives the same outcome (no die).

## Consequences

- Throw-ins after duels, loose-ball duels and second balls gain their cause; possession after a tackle stops being instantaneous.
- Open, next ring: the direction from both bodies (the carrier's shielding body deflects it too), and the defender who chooses how to go in (win it, poke it, put it out) as a choice in his scene (ADR-042 §2).
