# L1 · The transfer market (`ds-contracts`, `ds-market`, `ds-budget`)

The plan for L1's market: contracts, transfers, loans and the minimum of money that supports them. Decision AR (maintainer, 16 November 2026): the market is in L1, and arrives right after 0.1, in 0.2 · Market and bench. With the real-match, LUNA and future-proofing filters; as with the coach, we write it now and test it by playing (decision M).

The overview is in [`L1.md`](L1.md); the actors and roles in [`L1-COACH.md`](L1-COACH.md) (decisions AH, AI).

## The principle

No price is written down anywhere. Every club has a sporting director as an actor, every player is an actor: the price arises from the negotiation between buyer and seller, and the transfer happens only if the player also accepts it. All choose with their characteristics, on estimates, without dice. ADR-060 put the market in the career: an ADR modifying it is needed, before the market step.

## What enters

1. **Contracts** (`ds-contracts`): duration, wage, expiry, renewal, the release clause where there is one. Renewal is a negotiation like a signing. At expiry the player is a free agent (zero parameter).
2. **Windows** as modular rules with their season of validity: the summer and winter ones, with their dates; the list of players is updated at every window, with the list rules as data.
3. **Transfers** (`ds-market`): permanent signing, sale, swap; **loans**, dry, with a right or an obligation to buy (and the obligation triggered by a condition, as happens in Italy); free agents.
4. **The minimum of money** (`ds-budget`): every club has a treasury, initially from its level (grade 3 in L1, declared), a budget for signings and one for wages. Sales free up budget; wages are paid every month. The real balance sheet (revenue, rights, sponsors, bonuses) is L2.

## The market's actors

**The sporting director** is an actor, built like the coach (decision AH). The tree is a proposal to be corrected branch by branch:

| Family | Characteristics |
|---|---|
| **Valuation** | the eye for the player (the breadth of his estimates), the reading of the market (how much he knows what a player is worth to others) |
| **Negotiation** | firmness, patience, ability to close |
| **Project** | how much he buys for his coach's idea, how much for the future, how much for the opportunity |
| **Character** | risk propensity, loyalty to the club's players |

The abilities (formulas): valuing a player, negotiating a signing, negotiating a sale, negotiating a renewal, building the squad.

**The player** decides with his characteristics: ambition, the bond with the club and the city, the desire to play, how much the wage weighs. He accepts, refuses or asks for more; he chooses among the offers he has. The agent as an actor is L2: in L1 the player negotiates for himself.

**The coach** tells the sporting director what he needs: the role, the profile, a name. The sporting director decides with his characteristics and the treasury.

## Value is an estimate

Everyone makes their own estimate of what a player is worth, from what they see: performance in matches (plane B), age, contract, role, who else wants him. Nobody reads plane A. Estimates of other clubs' players are broad (decision 4), as wide as the sporting director's eye: in L1 you buy a bit blind, as before data; scouts as people, who narrow the estimates, are L2. For players who have played against you, the estimate is tighter: you have seen them.

## The negotiation, without dice

A negotiation is a series of dated offers and replies, one per day at moments of the day: the offer, the counter-offer, the agreement or the breakdown. Every reply comes from the characteristics of whoever replies and from his estimate. The result is deterministic: the same world, the same offers on the same days give the same negotiation. You negotiate with the club and then with the player; the transfer closes only with both.

## Who does it: the playable position

The sporting director's position is playable already in L1 (updates decision AK). Two ways of playing the market:

- **as coach:** you ask the actor sporting director, who decides himself;
- **as sporting director:** you do the negotiations yourself, with the treasury the club gives you; the actor coach tells you what he needs, and if you buy him a player he does not want, he reads it with his characteristics.

The other clubs all have their own actor sporting director.

## The tests

- **Twins:** two players identical except for the bond with the club, the same offer, and the more bonded one stays; two sporting directors identical except for firmness, and the firmer one sells for more; the same player with a long contract and one expiring, and the expiring one costs less.
- **Determinism:** ten years of market with the same hash; the market switched off leaves today's season (fixed squads, automatic renewals).
- **The rules:** no signing outside a window, no list outside the rules, no club below zero beyond what the rules allow.
- **Calibration (grade 2):** how many transfers per window, how many loans, the distribution of prices and wages by club level, against the real reference seasons.

## Outside L1

Agents as actors; scouts as people; the full balance sheet (revenue, rights, sponsors, bonuses), the playable president; the youth academy and academy players; financial fair play and the leagues' economic rules. All L2.

## Open questions

- [ ] The real rules of the list (how many players, how many grown in the club and in the country) and of the windows: from the official regulations, cited in `SOURCES.md`, before the market step.
- [ ] The sources for calibration: the real transfers of the reference season (Wikidata for moves, decision H); for prices and wages, a source with a clean licence, to be found.
- [ ] The initial treasury per level: grade 3 declared in L1, with its register.
