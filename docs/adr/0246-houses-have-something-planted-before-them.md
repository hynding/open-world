# 0246: Houses have something planted before them

Date: 2026-12-27. Status: accepted.

## Context

The walls of houses met bare ground. The map has a hedge only where somebody has drawn one.

## Decision

- `ow_built::hedges_mesh` plants a clipped hedge before three in ten buildings that nobody
  trades in, and shrubs, some in flower, before four or five in ten. They stand along the wall
  that looks on the street, clear of doors and garages, where the street is at least 9 m off
  and about as high as the house.
- They are drawn from near only, with the picture of leaves that trees have, and are not
  solid.
- No balcony hangs lower than the top of the awning of a shop on the same wall.

## Consequences

- A house has at most 400 triangles more while it is near, and tiles are unchanged.
