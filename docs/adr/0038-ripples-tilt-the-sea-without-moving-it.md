# 0038: Ripples tilt the sea without moving it

Status: accepted, 2026-12-25.

## Context

The sea was drawn as a flat sheet of one colour. The renderer port could
not say that a surface moves, and making new meshes of waves each frame
costs too much out to the horizon. The simulated sea (`Ocean`) is calm on
the maps we ship, so nothing floats up and down.

## Decision

- **The port's material gains `ripples`**: at most eight trains of waves,
  given in waves for each unit of the texture coordinates, with a
  steepness and a period. They tilt the surface for lighting and do not
  move it. Ripples too small to make out make the surface rougher
  instead, which gives the broad glitter toward the sun.
- **A renderer may leave them out.** The null renderer and the thin one
  check them and draw a flat surface.
- **The waves come from the wind** (`ow_ocean::ripples`): their total slope
  follows Cox and Munk's measurement of 1954 and their speed that of waves
  in deep water. They are from 32 m to 0.9 m long.
- **They repeat with the tiles.** A whole number of waves crosses a tile of
  level 15, and coarser tiles repeat them, so no seam shows. The water's
  texture coordinates now go from 0 to 1 across a tile.

## Consequences

- The wind for the ripples is fixed at a light sea breeze. A storm does not
  yet roughen the sea.
- The pattern repeats every 600 m or so.
- Crests have no height, so the edge of the sea at the horizon and against
  a hull stays straight, and waves do not lift boats.
- Tiles finer than level 15 would show seams. None are built.
