# 2155: What a page does for arriving tiles comes in shorter pieces

Date: 2027-01-02. Status: accepted.

## Context

A page does in its frames what other builds do beside them. Flying over the town at night had the longest
frames of all plays measured, and most of what was too long in them was made for tiles that had
just come: 40 trees took up to 19 ms, and the arms of car parks up to 12 ms of a tick.

## Decision

- Leaves that grow into a house are cut away by looking at that tree alone. Before, every tree by a wall
  went through all the trees already in the mesh, so the last ones of a tile took the longest. 24
  trees are made in a step, no longer 40.
- Where the arms of car parks stand is worked out with the rest of a tile, beside the tick and with the
  same `StreetRoom`. Where players have planted trees in the tile it is worked out anew.
- How far a thing along a street is, for whether all there is to it is drawn, is measured with the
  height of the eye over it. Whoever flies over a street had all of it made again and again in detail that
  nobody can see from there.

## Consequences

- The trees and the arms are the same as before.
- From more than 110 m up everything along the streets is drawn as plain boxes, as it was from
  110 m along a street.
