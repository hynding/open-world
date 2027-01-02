# 1870: A part of a bridge falls as a change to the map

Status: accepted
Date: 2027-01-02

## Context

A bridge is part of the mesh of its tile and of the lanes that traffic drives on. A strong
earthquake or an explosion should bring a part of one down, with whoever is on it, and the traffic
has to treat the gap as closed until it is mended.

## Decision

- The parts of the bridges of a tile follow from the tile (`ow_built::bridge_parts`), so that server
  and client find the same. Which are down is one more kind of change to the map (`Changes::down`),
  told in `BridgesDown` and kept in the save.
- What falls is a few pieces that the server moves (`ow_destruction::falls_as`): a ramp, two halves
  or flat. They are bodies that carry what stands on them, so a car rides its piece down by the
  physics of every engine. They stay as what lies under the gap.
- The lanes stay whole. Traffic is kept off the gap, and off what lies on the road below, by things
  in the way at their edges, and no new traffic is sent over it.
- Some days later (`bridge.mended_days`) the part is back, when nobody is near to see it.

## Consequences

- The play message, the save and the server message have new versions.
- Only bridges with so much room under them fall (`bridge.least_up_m`).
- Trains do not stop for a bridge of their own: railway bridges do not fall.
