# 0285: Running tracks and cemeteries are grounds of a tile

Date: 2026-12-28. Status: accepted.

## Context

The map has the running tracks of the schools and the cemeteries of the region, one of them
with some ninety thousand soldiers in it. Tracks were bare earth round a painted field, and
cemeteries were empty lawns.

## Decision

- Built tiles, now of format 13, know three more kinds of ground: running tracks, cemeteries
  and cemeteries of soldiers.
- A track is a strip whose outline goes along its outer edge and back along its inner one.
  Lanes and the finishing line are worked out from that, so nothing else is stored.
- Headstones are not stored either. They follow from the outline and the seed, in squares of a
  fixed size: rows of upright white stones for soldiers, and stones of several shapes and
  greys with gaps elsewhere. None stands on a road, a path or in a building.
- A client makes the squares near the viewer whole, and farther ones as the fronts of the stones
  alone. A square is made again when the ground under it has changed, as it does while finer
  terrain arrives.

## Consequences

- Built tiles must be made again.
- The stones carry no names, and none stands where one does in life.
- They are not solid: people and cars go through them.
