# The design loop of the chain (interface work)

> For an order marked `tier design` (the watchdog gives it a free model that sees images: Kimi K3.1 Pro first). The maintainer's wish of 2026-12-02: interface work without the usual frustration, so the model looks at what it builds and corrects it before anyone else has to.

## Where the requests come from

The maintainer writes what he wants, in Italian, in the opencode session **"Catena - design (scrivi qui cosa vuoi nell'interfaccia)"**, from the phone or the desktop. The watchdog copies each message to `target/design-requests.md`. The coordinator turns each new request into an order marked `tier design` (one screen or one change per order), with: the screen, what must change, the reference images if any (`context/previews/`, `target/design-refs/`), and what "done" looks like.

## The loop, for each order

1. **Look first.** Build the GUI and capture the screen as it is today, before touching anything:
   `pwsh -File context/scripts/capture-window.ps1 -Exe <the built exe> -Arguments "<flags to reach the screen>" -Title "<window title>" -Out target/screens/<NNN>/0-before.png -WaitSeconds 8`
   Open the PNG and look at it; open the reference images too.
2. **Write down the target** in three to six checkable lines (what is where, sizes, colours, the words on screen): this is what each round is judged against.
3. **Change the code** (egui in `tools/ds-gui-*`; the word tables in English, as the repo's rule).
4. **Build, capture, look:** `target/screens/<NNN>/<k>-after.png`. Compare with the target line by line: say which lines hold and which do not.
5. **Repeat** 3-4 until every line holds, at most **five rounds**. A line that still fails after five rounds goes to the report as a doubt, with the last screenshot.
6. **Checks** as for any order (fmt, clippy, the GUI crate's tests); no `SIM_VERSION` bump unless the engine changed.
7. **Report** as `OPENCODE-CHAIN.md` asks, plus: `screens: target/screens/<NNN>/` (before and last after) and the target lines, each `ok` or `not yet`.

## Rules of taste (unless the request says otherwise)

- The project's own GUI decisions win: read the ADRs and notes on the GUI (`doctrine/adr/` on views and presentation, `context/previews/`) before changing a look.
- One change per order; never restyle what the order did not name.
- Readable first: contrast, sizes, alignment, the same spacing everywhere; then beauty.
- No invented data on screen: what is shown comes from the game (ADR-112's planes).
