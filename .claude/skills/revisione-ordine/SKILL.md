---
name: revisione-ordine
description: Review a reported opencode order (branch oc/NNN) with the chain's checks and decide merge / fix order / question to the maintainer.
---
# Review a chain order

1. Read the order in `target/opencode-orders.md` and its report in `target/opencode-log.md`.
2. Apply **the eight checks** of `context/plans/2026-12-02-chain-work-plan.md` ("How to review an order"), in order, the first that fails decides; reading the diff `git diff origin/main...oc/NNN` yourself: never trust the report alone.
3. Always also check: the order done and nothing more; no test threshold changed; A5-bis respected; `context/STATE.md` untouched; a behaviour change carries its whole kit (skill `cambio-comportamento`); every `DD?` of the report answered or sent as `Q-n`.
4. Outcome (ROADMAP "The loop"): all pass → merge with skill `chiudi`, register line, order `merged`; a check fails → a fix order (third failure → `M-n`, skip the track); the measure got worse → keep the branch, `Q-n`.
