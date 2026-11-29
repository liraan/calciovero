# The operator's loop (opencode), with Claude Code active

> Read once; then follow it to the end, without waiting for anyone. Claude Code is the only one who writes to `main`; the operator investigates L0 read-only and proposes corrections as diffs.

## The loop, repeated to the end

1. **Align:** in the worktree `C:/Users/liraan/calciovero-oc`, `git fetch origin && git checkout --detach origin/main`. Note the hash.
2. **Reread the orders:** `C:/Users/liraan/calciovero/target/opencode-orders.md` (Claude Code updates it). Take the **first order not yet done** in the register. If there are none, do the permanent order: measure `ds-reference` on 42..101 at the current hash and investigate the furthest out-of-band metric that the register does not already have a verified cause for.
3. **Investigate** (parallel subagents, one per cause, if you can; each with its own `CARGO_TARGET_DIR`: `target-oc-a`, `target-oc-b`, …; never `target/` nor `target-claude/`): the match records, the seeds, the code. A probe is written in `tools/ds-reference/examples/` of your worktree and is not committed.
4. **Append the report** at the end of `C:/Users/liraan/calciovero/target/opencode-log.md`, below the last one, never overwriting:

```
## RUN n · <date and time> · HEAD <hash> · order: <which>
metric | value against real
chain: cause → effect, from the fact on the pitch
code: file:line
proof: seeds, ticks, counts from the records
certainty: verified | plausible
proposed correction: (a diff, or "none: a doctrine choice is needed, DD?")
```

5. **Go back to step 1.** Do not stop to ask: if an order asks for a doctrine choice, write "DD?" in the report and move to the next one.

## The rules that are not touched

- Every out-of-band metric is a bug to find, never a number to retouch (A5-bis: no number chosen by looking at the metric it produces).
- Never change a test's threshold; no dice (ADR-035); plane A is read only by `ds-db` and `ds-orchestrator`.
- One cause per proposed correction; the diff must be applicable to `origin/main` at the hash of the report.
- Do not write to `main` nor push: Claude Code brings the corrections.

## What to read the first time

`CLAUDE.md`, `context/HANDOFF.md` §3-§6 (the rules, the queue, the procedures, the traps), `context/NEW-AI-PROMPT.md` §6 and §8, the latest measure in `context/plans/L0-CALIBRATION.md`.
