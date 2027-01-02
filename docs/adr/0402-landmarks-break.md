# 0402: Landmarks break piece by piece

Status: accepted
Date: 2026-12-29

## Context

Cars and blasts brought down trees, poles, fences and walls of the map, but landmarks, which are
models of our own, stood whatever struck them.

## Decision

- A landmark that says what it is `made_of` can break. The piece that a car strikes, or that the push
  of a blast is too much for, breaks by the energy rule that all else follows, with the mass of a
  metal profile as a hollow one. Pieces that are more than 1.6 m wide
  both ways never do.
- `ow_assembly::Holding` works out once which pieces touch. What no longer hangs together with the
  ground comes down too.
- Broken pieces are kept in the damage book as `ObjectKind::Prop` with numbers from 2^24, 4,096 to a
  landmark, in the level 18 tile of its foot. Neither messages nor saves change.
- A landmark that somebody broke is put up again once nobody has been within 400 m of it for ten
  minutes (`destruction.landmark_mends_s`). Its rides are shut until then.
- A landmark can also have the map's own fences round it left out (`Cleared::with_fences`).

## Consequences

- A landmark is several bodies of up to 96 pieces, so that only one is made anew when a piece goes.
- What hangs on by one touching piece stays up: how much weight something bears is not worked out. A
  lifeguard tower without its legs rests on its ramp.
- `check_broken_landmark` drives a car through the post of a shelter and under a bar, loads the save,
  and sees it mended.
