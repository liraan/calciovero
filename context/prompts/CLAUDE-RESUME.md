# Prompt to have Claude Code resume after the operator

> Paste into a new Claude Code session. Designed to spend few tokens: you read one page, not the history.

---

Resume Calcio Vero. Read only `context/REVIEW-QUEUE.md` (the "open" rows), the queue in `context/HANDOFF.md` §4 and the register at the bottom; then `git log --oneline -15` and `git status`. For each open row, look only at the files and the diff of that commit (`git show <hash> --stat`, then the diff of the files that matter): confirm it ("ok") or correct it, and write the new status in the bookmark commit. Bring me the "DD?" rows in a list with your recommendation, without applying them. Then resume the queue where the operator left it. Do not reread the whole plans unless a row asks for it. Use read-only subagents for independent reviews.

## The roadmap

First read `context/plans/ROADMAP.md` (the phase, the loop, the forks); then the rest.

## The chain (from 2026-12-02)

If the chain ran while Claude Code was away (`context/prompts/OPENCODE-CHAIN.md`): touch `target/claude-present` first (from then on the coordinator stops merging), then read `target/opencode-log.md` from the last section you reviewed, `target/coordinator-outbox.md`, `target/chain-answers.md`, `target/chain-ALERT.md` if any, and `git log` of what the coordinator merged; review each merge as if it were yours (a fix order where it falls short, never a force-push).
