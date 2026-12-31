# 0912: Blocks of flats have one flat to walk into

Date: 2026-12-30. Status: accepted.

## Context

People in blocks of flats could not be visited: only buildings that look like a house had a
front door and rooms.

## Decision

- A building of the purpose flats has its street door open into a flat on the ground floor
  (`ow_built::flat_doors`), laid out as a house is but with one floor and at most 120 square
  metres of it.
- Such a door is a `House` of the server with `is_flat`. It has a bell and can be broken open.
  It is not for sale, has no garage and no alarm.
- On the map 1,375 of these flats have their front door where the building's lift is taken.
  The list at such a door has the lift as its third line, and the use key opens the list
  rather than the lift. Everywhere else the use key takes the lift as before.

## Consequences

- 3,344 more doors on the map beside those of 63,477 houses. Tiles do not change.

## Left out

A hall with stairs and the flats over it, and buying a flat.
