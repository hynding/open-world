# 0050: Streets are painted from their kind

Date: 2026-12-25. Status: accepted.

## Context

The map gives a road a line, a width and a kind. Drawn as that and no more, a
street was a grey ribbon laid on the ground, with nothing to tell a boulevard
from an alley but its width.

## Decision

- `streets_mesh` draws the roads, and beside and on them what a street of
  that kind has in California: a pavement with a kerb, a strip to park on
  along streets with houses, a pair of yellow lines down a main road, dashes
  between lanes, and edge lines on a motorway.
- Each of these is a strip a set distance from the road's line. It is left
  out wherever another road, or a building, is in its way, which is asked
  every metre against a plan of the tile cut into squares.
- It is all in the mesh of the roads, coloured by its corners, so it costs no
  further draw. Tiles coarser than level 15 have the roads alone.
- Nothing new is stood on: the ground of the play world is as it was.

## Consequences

- Everybody who holds the same tile sees the same street, with nothing more
  in the tile files.
- The lines are what is usual, not what is there. One-way streets, turning
  lanes, bus lanes and medians are not in the tiles.
- A road in the next tile is not seen, so a pavement can run across the mouth
  of a side street that lies wholly past the edge of a tile.
- Crossings are not painted: where people cross is decided by the traffic
  lights, which the mesh does not know of.
