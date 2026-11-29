# ADR-087 — The shot does not become accurate because it is close (OI-100)

- **Status:** Accepted (delegated, 2026-11-20) — to be reviewed by the maintainer
- **Date:** 2026-11-20
- **Decision:** DD-27
- **Amends:** ADR-054 §Decision 1 (the angular form of the error), ADR-076 (shot height)
- **Depends on:** ADR-035 (no dice), ADR-051 (the football family), ADR-052 (the scene read), ADR-057 (self-control)

## Context

`error_ref_rad` 0.062 comes from Shimotashiro and Shinya 2024: stationary kicks at
**11 m**, ball on the ground, no opponent, with a spread of about 0.57 m per
axis (ADR-054). The engine applies it as a constant angle: the spread is
`distance × angle`. Below 11 m the spread shrinks in proportion,
until at 3 m the shot is almost infallible. In the same 60 matches 42..101 the
sub-11 m mirror is still too accurate (96% against StatsBomb's 46%,
even before the maintainer asked for the first-time shot): the
failure criterion written in `L0-match/balance/SOURCES.md` for `error_pressure_rad`
triggers, and asks for the ADR on the form of the error, not for another number.

The cause is not distance in itself. At 3 m from the goalkeeper the footballer does not have
the time and the body he has at 11 m over a stationary ball: he has the opponent on him, the
ball arriving, his step unsettled, the goalkeeper closing. The available time and the
body's set-up are already in the scene read — pressure, step (`gait`), run and body cross, fatigue — and the maintainer has
asked that the error depend on them as well as on pressure. What cannot be true is that, having less time and less space, the *absolute*
error becomes small only because the distance is small. The first attempt (trial SIM 166
— adding the first-time shot at every reception) raised shots from
30.5 to 40.5 per match against the real 24.6 and pushed goal kicks out of
band: the cause was real, but the implementation was a puppet that won too
often. It was reverted without touching seeds, bands or assertions.

## LUNA

The finger: the error angle, the distance in centimetres, the phase of the step, the
tick counter, the `Shot` event with its `on_target`.

LUNA: the same footballer, with his finishing, his foot, his
self-control, his run and his reading, who in front of a nearby goal
chooses where to shoot and kicks with the body he has at that moment. He does not change
identity from 11 m to 3 m: what changes is the time he has, his set-up and the goalkeeper in
front of him. The error is his measure of himself, not a gift from the engine.

## Decision

1. **The measured width does not shrink below the measured distance.** For the
   shot, the distance used for the error is the greater of the real distance and
   **1100 cm**, the distance of the sample from which `error_ref_rad` comes. This is not a
   new number: it is the distance already declared of ADR-054's source. Above 11 m
   the model does not change; below, the shot keeps the absolute spread that the
   same technique has at 11 m, while the time and set-up already read (pressure,
   step, run, cross, fatigue) continue to decide *how much* and *where*
   he errs. No die (ADR-035).
2. **The footballer does not see it, so he does not use it to aim.** ADR-054 §4:
   he reads the angle of his technique and the pressure, but not the phase of the step with
   which the foot meets the ball. The minimum width is the part of the error
   that comes from set-up and time, not an aim he can choose: therefore
   `aim_inside` stays `distance × angle` and the choice of shot does not change. It is not
   a puppet: only what the contact does to the ball changes, not an order
   given to the player. The puppet twin holds (the same scene gives the
   same choice).
3. **It holds for the shot and for the header.** The header uses the same
   `error_rad_composed` and the same angle; the same effective distance applies
   to its spread, without a separate rule. Passes do not: their
   accuracy has its own reference and destination and stays intact.

## Rejected

- **Raising `error_pressure_rad` further:** the 11-18 m band is already at 48% against
  46%; at 0.16 it drops to 28% and worsens everything. `SOURCES.md` explicitly forbids
  seeking another number after this failure criterion.
- **Reinstating the SIM 166 first-time shot:** it increases shots outside the box and breaks
  goal kicks; the cause is to be sought in the form of the error, not in
  the count of chances.
- **A different error per zone:** that would be a table of cases, not the
  reading of one same player with different abilities.

## Consequences

- `SIM_VERSION` +1, goldens regenerated, entry in `CHANGELOG-SIM.md`, P1 and twin
  in the shot tests, measure 42..101 and the authoritative table updated.
- The number of shots and the choice of shot do not change: what changes is where the
  ball arrives when the shot is taken close. The expected measure is fewer shots on target
  below 11 m, with the other bands and the goals to be rechecked.
- No merge into `main` without authorisation.
