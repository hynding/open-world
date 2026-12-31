# 0352. Leaves are cut back at walls

Date: 2026-12-31. Status: accepted.

## Context

The map has many trees nearer to a house than their crown is wide. Nobody saw what grew through the walls until homes could be walked in.

## Decision

- The mesh of a tree seen from near leaves out every triangle with a corner inside a building of its tile, or within 0.12 m of its wall, below the top of the building.
- A tree that the map has inside of a building is left as it is, and so are trees as they are drawn from far off.
- Bunches of climbing plants are bent flat against their own wall.

## Consequences

Trees beside houses look clipped on that side, as they are in gardens. Where trees stand, how high they are and what is solid does not change. A tree near a building of the next tile can still reach into it.
