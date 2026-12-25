# 0080: Landmarks stand in place of the map's blocks

Date: 2026-12-25. Status: accepted.

## Context

Buildings come from the map as outlines with a height. A few places are known
by their shape, and a plain block there makes the whole town look wrong. The
Pacific Wheel already stood in place of its block, with code of its own in the
viewer and the server.

## Decision

- A `PlacedLandmark` is a model, a place, a compass direction and the blocks it
  clears. The viewer and the world server are given the same list. Both leave
  the cleared blocks out of the tiles, so nothing in the tile format changes.
- A model is an `ow-assembly` assembly, as the wheel is. Pieces gain three
  shapes (prism, gable and dome) and a light of their own colour, and
  `lettering` writes words with them.
- `Track` is a closed way through points. A train on it goes as fast as its
  height allows, and where it is follows from the shared play time alone, so
  every player sees it in the same place with no message sent.
- The viewer draws a landmark whole when near and as one plain mesh from
  further off. The server makes one fixed body of its larger pieces while a
  player is within 500 m.

## Consequences

- `check_landmark`: a player walks through where the block was and is stopped
  by the model's wall, on every physics adapter with triangle meshes.
- Lights and windows go out with the power, as in the rest of the town.
- Landmarks do not break or burn, and a moving train meets nobody. Riding it
  would go the way the wheel's cabins do.
- A shop the map had in a cleared block goes with it.
- A recording must be replayed with the landmarks it was made with.
