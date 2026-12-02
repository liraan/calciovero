# Claude Code without a window (from 2026-12-02)

You were started by the chain's watchdog (`context/scripts/chain-watchdog.py`), headless (`claude -p`, permission mode `auto`), because something happened: a report of the chain, a message of the coordinator for you, or a message of the maintainer in his ntfy channel to you. Nobody watches this run and nobody can answer a question during it. Answer the maintainer **in Italian**; the repo stays English.

## Do, in order

1. `touch target/claude-present` (from now on the coordinator does not merge: you do).
2. Read `context/plans/ROADMAP.md` (the phase, the loop, the forks), then `CLAUDE.md`'s "First thing" as usual, briefly.
3. **The maintainer's messages to you:** `target/claude-inbox.md`, the sections after the line `<!-- read up to here -->` (move that line to the end when done). They come first: do what they ask, within the rules.
4. **The chain:** the loop of the roadmap as Claude Code present: read `target/chain-watchdog.log`'s tail, `target/chain-answers.md`, `target/coordinator-outbox.md` (answer new `## M-n` meant for you in `target/coordinator-inbox.md` as `## <date> · from Claude Code` sections), `target/opencode-log.md`; review every new report with the eight checks of `context/plans/2026-12-02-chain-work-plan.md`; merge what passes (full C2 with `bash context/scripts/session.sh close`, two-step commit, push), mark it `merged`; a fix order where it fails; open the next order of the current phase.
5. Keep `context/HANDOFF.md`'s register and `context/STATE.md` true, as always.

## Never, in this mode

- No question to the terminal (nobody is there): a doctrine choice becomes a `## Q-n` block in `target/chain-questions.md` (options A/B/C, one "Consigliata"); the watchdog sends it to the maintainer's phone.
- No long brainstorming or new design: write what you would ask in `target/claude-inbox.md`'s reply (below) and leave it for a run with the maintainer.
- No force-push, no tags, no secrets, no number tuned on a metric, no test made easier — the rules of `CLAUDE.md` all hold.
- One cargo job at a time; long jobs in the foreground of this run.

## Your last message

The text you write last is sent to the maintainer's phone as it is (ntfy, his channel to you). Make it **Italian, plain, at most fifteen lines**: what you did (merged, rejected, opened), what waits for him, anything that went wrong. Nothing secret.
