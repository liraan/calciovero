# The chain (since 2026-12-06 in its own repo)

The agents' chain that works on this repo lives in **`calciovero-chain`**
(`C:/Users/liraan/calciovero-chain`, private GitHub `liraan/calciovero-chain`):
the tick (one scheduled task, every minute), the opencode sessions with one
agent per role and hard permissions, the bus, the Matrix bot. Its README is the
reference; the old launchers (`chain-watchdog.py`, `start-chain.ps1`, the
headless Claude run) are retired and were removed from this repo.

What stays here, because it is about working on the game:

- `context/plans/ROADMAP.md` and the plans it points to (the orders come from there);
- `context/prompts/OPENCODE-COORDINATOR.md` (how an order is reviewed and merged) and
  `context/prompts/OPENCODE-DESIGN.md` (the design loop);
- the review list in `context/plans/2026-12-02-chain-work-plan.md`;
- the orders table `target/opencode-orders.md` and the reports `target/opencode-log.md`.

The rules that bind every order (C2, the two-step commit, A5-bis, SIM bumps,
English in the repo, free models only) are this repo's `CLAUDE.md` and
`context/RULES.md`, unchanged.

**People.** The maintainer talks to the chain only through Matrix; Claude Code
only through the bridge (`target/bus/cv-claude-in.jsonl` in,
`target/bus/cv-claude.jsonl` out). A merge needs the maintainer's approval
(`approva NNN` in the room); a row a model marks `merged` without it is put back
to `reported` by the tick.
