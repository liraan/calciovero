---
name: chiudi
description: Close a piece of work on Calcio Vero - run C2 (full or reduced path), then the two-step commit (work first, then the STATE.md bookmark). Use before every push.
---
# Close a piece of work

The rules are in `context/RULES.md` C2/C4 and `CLAUDE.md`; this is the order to follow them in.

1. Pick the path: a core crate (`ds-core`, `ds-model`, `ds-db`, `ds-orchestrator`, `ds-calculator`, `ds-match`, `ds-stats`) or `Cargo.toml`/`Cargo.lock` touched → full C2; otherwise the reduced path (`RULES.md` C2, "Reduced path").
2. Full: `bash context/scripts/session.sh close`. Reduced: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p <touched crates>`, `cargo test --release -p ds-match --test suite golden_l0`, `bash context/scripts/gates.sh`. Any red: stop and fix, never weaken a test.
3. Commit the work **without** `context/STATE.md`.
4. Commit the bookmark: "Last commit verified" in `context/STATE.md` = the hash of step 3, trailer `Verified: C2-green` / `C2-ridotto` / `C2-not-run (<reason>)`; `Delegated-Decision: DD-n` if a DD was taken.
5. Push to the session's branch only. No force-push, no tags.
