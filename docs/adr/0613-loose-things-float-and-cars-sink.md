# 0613: Loose things float and drift, and cars fill and sink

Date: 2026-12-30. Status: accepted.

## Context

Physics engines know nothing of water. A crate that fell off the pier went to the bottom like a
stone, and a car driven into the sea drove on along the bed.

## Decision

- **The server pushes what is in the water each tick**: up by the water it takes the place of,
  against its motion by drag, along with the current and a little with the wind. The maths is in
  `ow_nature::afloat`, with the rules `afloat.*`; the engines are only given impulses.
- **Whether something floats follows from its mass and size.** Pieces of wood and balls do, stone
  and steel do not.
- **A car floats for about a minute** (`afloat.car_floats_s`). Its engine dies as the water comes
  in, it goes down by the nose, and whoever is in it is told in time to get out.
- **A strong wind rolls and carries light things** on land by the same maths.

## Consequences

- Pieces that would be cleared away stay two minutes while they float.
- `afloat.enabled` 0 gives the old way. `check_nature` floods a street, looks that things ride at
  the top of it and that a car goes down.
- Boats keep their own model and do not feel the density of the water. Water does not fill a car
  through broken windows faster.
