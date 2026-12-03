# The chain: Claude Code orders and reviews, opencode builds (from 2026-12-02)

> **Read `context/plans/ROADMAP.md` first** (where the project goes, the current phase, the loop and its branches); then this protocol.

> Replaces `OPENCODE-LOOP.md` while the chain runs. Read once, then follow it to the end without waiting for anyone. Claude Code writes to `main`; when Claude Code is away (`target/claude-present` older than 3 hours) the coordinator does (`OPENCODE-COORDINATOR.md`, the maintainer's rule of 2026-12-02).

## The roles

- **Claude Code** writes the orders, reviews the work, merges to `main`, keeps the doctrine (A5-bis, DD, the questions to the maintainer).
- **opencode** carries out one order at a time on its own branch, runs every check and measure the order names, and writes a short report. It never commits to `main`, never pushes, never merges.

## The loop

1. **Align:** in the worktree `C:/Users/liraan/calciovero-oc`: `git fetch origin && git checkout -B oc/<NNN> origin/main` (NNN the order's number; the worktree shares the repository's refs, so Claude Code sees the branch without a push).
2. **Take the order:** the first order in `C:/Users/liraan/calciovero/target/opencode-orders.md` whose status is `open` and whose number has no report yet. If none: stop and write `## WAITING · <time>` at the end of the log.
3. **Do it:** exactly what it says, no more. Commit on `oc/<NNN>` in the repo's style (English, two-step commits are Claude Code's job: do **not** touch `context/STATE.md`). Every Rust change: the checks the order names, at least `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and the tests of the touched crates.
4. **Memory:** one cargo job at a time on the machine, `CARGO_BUILD_JOBS=1`, your own `CARGO_TARGET_DIR=C:/Users/liraan/calciovero-oc/target-oc` (never `calciovero/target`). Long jobs in the foreground.
5. **Report** at the end of `C:/Users/liraan/calciovero/target/opencode-log.md`, never overwriting, in this form and no longer than it needs:

```
## ORDER NNN · <date time> · branch oc/NNN · HEAD <hash> · base <origin/main hash>
done: yes | partly | no (why)
changed: file — one line each
checks: fmt ok | clippy ok | tests <crates> <passed>/<total> | the others the order names
numbers: the tables the order asks for, as printed
doubts: what you were not sure of, or "none"
DD?: a doctrine choice you met and did not make, or "none"
```

6. Set the order's status to `reported` in the orders file, then go back to 1.

## The rules that are not touched

- A5-bis: no number chosen by looking at the metric it produces; a number comes from a source, from the engine's own physics, or the order gives it.
- Never change a test's threshold. No dice (ADR-035). Plane A is read only in `ds-db` and `ds-orchestrator` (ADR-112).
- A behaviour change (an order that says so): bump `SIM_VERSION`, an entry in `L0-match/CHANGELOG-SIM.md`, the goldens and seeds regenerated, a twin test red before and green after, the measure the order names.
- English everywhere in the repo. No secrets.
- If the order is unclear or asks for a doctrine choice: do what is clear, write the rest under `DD?`, report, and stop at that order.

## What to read the first time

`CLAUDE.md`, `context/HANDOFF.md` §3-§6, `context/RULES.md` C2, the plan the orders point to.

## The models (Claude Code picks them per order; set 2026-12-02)

The maintainer's rule: **free models only** (cost 0 per token). Claude Code names the tier in the order and, when it drives opencode through its server, sets the model (today by the default `model` of `~/.config/opencode/opencode.json` and a server restart: the prompt's own model field is not honoured by the 2.4.3 server); opencode never changes it on its own. Keys are set in opencode for opencode, OpenRouter (its `:free` models have daily limits), GitHub Copilot, Google, Scaleway, Thinking Machines, NVIDIA and Anthropic; only the free models among them are used.

| tier | for | models, in order of preference |
|---|---|---|
| 1 | mechanical orders: probes, data files, docs, regenerations, measures | `opencode/big-pickle` (the default) → `opencode/hy4-flash-free` → `opencode/deepseek-v4.1-flash-free` (200k context: not for long sessions) → `openrouter/google/gemma-4-31b-it:free` → `freellmapi/auto:smart` (the local FreeLLMAPI pool of free providers, `C:/Users/liraan/tools/freellmapi`, started by `start-chain.ps1`; the serving model varies per request) |
| 2 | a behaviour change of the engine, a cause to find, a review that failed once | `nvidia/moonshotai/kimi-k3.1-pro` → `nvidia/mistralai/mistral-large-4-1t-a52b` → `opencode/nemotron-3.5-super-vl-free` → `openrouter/nvidia/nemotron-3-ultra-550b-a55b:free` → tier 1 with the `plan` agent first, then `build` (so `freellmapi/auto:smart` last) |
| design | interface orders (`tier design`, `OPENCODE-DESIGN.md`): the model looks at the screens it builds | `nvidia/moonshotai/kimi-k3.1-pro` → `nvidia/mistralai/mistral-large-4-1t-a52b` → `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` → `opencode/mimo-v2.6-flash-free` (all see images) |

When to move:
- an error of the provider (401, 429, quota, model unavailable): the next model of the same tier, same order;
- the same order rejected twice at review for its quality, or a cause not found: one tier up;
- a session near its context limit: a new session, same model, with the order and the last report only;
- every model of a tier unavailable: stop and report; never a paid model.

## The watchdog (from 2026-12-02)

`context/scripts/chain-watchdog.py` runs on its own (started by the desktop icon "Calcio Vero - catena", `context/scripts/start-chain.ps1`, which leaves a running one alone; log `target/chain-watchdog.log`, state `target/chain-watchdog.json`). It keeps the opencode server up, gives each open order its own session on the first free model of its tier (an order whose text says "tier 2" is tier 2), nudges an idle session that has not reported, moves to the next model on a provider error or after four nudges with nothing new, and writes `target/chain-ALERT.md` when a tier is exhausted. When no order is open it wakes the coordinator (tier 2), which reviews, merges when Claude Code is away, and opens the next orders.

## The maintainer's commands from the phone

One word written in either ntfy channel, read by the watchdog within five minutes: `stato` (a notice with the open order, the orders waiting, who merges, the server, the last event), `pausa` (messages keep flowing, no work starts; `target/chain-paused`), `riprendi`, `subentra` (the coordinator takes over now, as if Claude Code were away: removes `target/claude-present`). `ancora` / `riprova` (the free models again now, from the first, without waiting for the three hours), `prossimo` / `cambia` (the open order moves to the next free model now), `comandi` (the list).

The two ntfy channels: the first carries **only the doctrine questions** (`Q-n`); every other notice (reports, sessions at work, coordinator messages, answers, the replies to the commands, the chain stopped) goes to the coordination channel.

A third channel, **reports**: the Italian summary of every report, a summary of the state at every merged order and every three hours by day (8-23, none at night), and the state again whenever the maintainer writes anything there.

**Claude Code without a window** (the maintainer, 2026-12-02): the watchdog starts `claude -p` in permission mode `auto` with `context/prompts/CLAUDE-HEADLESS.md` when a report, a coordinator message or a message of the maintainer in his fourth ntfy channel (to Claude Code) arrives, or every two hours while an order is open; never while a session with a window has touched `target/claude-interactive` in the last 30 minutes. Its last message goes to that channel. A failed run (the weekly credit) rests six hours and the coordinator goes on.

**Remote Control** (Claude Code from the Claude app, session "Calcio Vero") is kept on by the watchdog only while Claude Code has credit: off while the windowless runs rest after a failure, on again after a run that succeeds.
