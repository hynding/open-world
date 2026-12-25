# 0093: Doors and leaves only near by, and meshes counted as packed

Date: 2026-12-25. Status: accepted.

## Context

The finest tiles are some 550 metres across. Doors, clumps of leaves and
fronds in all of them take more memory than the streets, and the built layer
already drew its city coarser than asked to stay within its share.

## Decision

- Buildings and trees have two looks: plain (`buildings_mesh_as`,
  `trees_mesh_as`) and from among them (`buildings_look_as`, `trees_look_as`).
  A tile gets the second when its edge is within 180 metres of the eye, and
  the first again past 260. One tile changes in a frame, the nearest first.
- The layer keeps 12 MB of its share free for what those tiles take more.
- The layers count a normal as 4 bytes, a colour as 8 and an index as 2 where
  that is enough, instead of 12, 16 and 4, because the renderer packs meshes
  that way (open-world-earth 0021).

## Consequences

- About a third less memory for each vertex, so more of the city is drawn in
  full detail.
- A renderer that does not pack takes more than the layers count.
