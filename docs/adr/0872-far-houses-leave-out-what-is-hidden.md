# 0872: Houses that are not close leave out what is hidden

Date: 2026-12-30. Status: accepted.

## Context

A house in a tile of level 15 is drawn plainly until somebody is close, and
then with its full look. The plain look still had boards under the eaves,
rafters, and holes cut round windows that a slope of ground covers. They were
over 40 in 100 of what such a house weighs, and too small to be seen from
where the plain look is used.

## Decision

- The plain look has none of the three. `buildings_look_as`, for the houses close
  by, has all of them.
- The fence posts share the corners of their sides.

## Consequences

- What is added to a house belongs in the look close by, unless it changes the
  outline of the house from across the street.
- `built detail drawn` in the log names what weighs most.
