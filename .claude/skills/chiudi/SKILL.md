---
name: chiudi
description: Close a piece of work on Calcio Vero - run C2 (full or reduced path), then the two-step commit (work first, then the STATE.md bookmark). Use before every push.
---
# Close a piece of work

The rules are in `context/RULES.md` C2/C4 and `CLAUDE.md`; this is the order to follow them in.

1. Run `bash context/scripts/session.sh close reduced` when no core crate (`ds-core`, `ds-model`, `ds-db`, `ds-orchestrator`, `ds-calculator`, `ds-match`, `ds-stats`) nor `Cargo.toml`/`Cargo.lock` is touched (the script moves to full by itself if one is); otherwise `bash context/scripts/session.sh close` (full). Both end with `gates.sh` and print the trailer to use (`RULES.md` C2).
2. RED: stop and fix; never weaken a test, never write the bookmark on a red close.
3. Commit the work **without** `context/STATE.md`.
4. Commit the bookmark: "Last commit verified" in `context/STATE.md` = the hash of step 3, trailer `Verified:` as `close` printed it (`C2-not-run (<reason>)` if it could not run); `Delegated-Decision: DD-n` if a DD was taken.
5. Push to the session's branch only. No force-push, no tags.
