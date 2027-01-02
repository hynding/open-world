# 0622: Street furniture has all there is to it from near by

Date: 2026-12-30. Status: accepted.

## Context

Benches, bins, hydrants, letter boxes, meters, shelters, signs and pumps were two to a dozen
boxes in the mesh of their tile. Models with slats, bolts and a word on a stop sign take 500 to
2,700 triangles each, and a tile can have hundreds of them.

## Decision

- `FittingKind::model` names the model of the library that each has. The boxes stay as how they
  look from far off, and as what they come apart into.
- What stands within 55 m of the eye is drawn with its model, in one mesh for each tile. The
  set is chosen for 80 m round, and changes only when something within 55 m is missing from it or
  something in it is beyond 110 m: about once every 25 m on the way.
- A job makes the new meshes, one tile at a time. Until it is done the boxes stay, so nothing is
  ever missing.
- A model's feet go 15 cm into the ground, as the boxes did, so that none floats on a slope.

## Consequences

- Nothing changes in the tiles, in the messages or in what one collides with.
- Flagpoles, street lights and helipads look as before.
- One more draw for each tile near the eye.
