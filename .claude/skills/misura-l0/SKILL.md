---
name: misura-l0
description: Measure the engine on ds-reference seeds 42..101 against the declared ranges (DD-121) and record it in L0-CALIBRATION.md. Use after a behaviour change or for a metric decision, not as a closing ritual.
---
# L0 measure

1. A measure is not a check (`RULES.md` C2): run it only after a behaviour change or when a metric decision needs it.
2. Run `cargo run --release -p ds-reference -- compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..101` (the window never changes, so measures stay comparable).
3. For a metric not yet comparable (crosses, interceptions, the two stoppage times): **write the source's own definition down before measuring**; if it is unclear, ask the maintainer. Never move a number to enter a range.
4. Write a section "## The measurement of <SIM>" in `context/plans/L0-CALIBRATION.md` in the house style: the table, before → after, how many of 24 metrics in the declared range. That count must not drop below `main`'s (rule 7 of the chain's review).
