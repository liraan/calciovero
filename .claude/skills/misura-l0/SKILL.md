---
name: misura-l0
description: Measure the engine on ds-reference seeds 42..101 against the declared ranges (DD-121) and record it in L0-CALIBRATION.md. Use after a behaviour change or for a metric decision, not as a closing ritual.
---
# L0 measure

1. A measure is not a check (`RULES.md` C2): run it only after a behaviour change or when a metric decision needs it.
2. Run `ds-reference` on seeds 42..101 (`cargo run --release --bin ds-reference -- --help` for the flags; the window never changes).
3. For a metric not yet comparable (crosses, interceptions, the two stoppage times): **write the source's own definition down before measuring**; if it is unclear, ask the maintainer. Never move a number to enter a range.
4. Write a section "## The measurement of <SIM>" in `context/plans/L0-CALIBRATION.md` in the house style: the table, before → after, how many of 24 metrics in the declared range.
