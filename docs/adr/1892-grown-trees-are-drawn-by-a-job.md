# 1892: The trees of a tile are drawn again by a job

Date: 2027-01-02. Status: accepted.

## Context

Trees grow, come back and change with the seasons. Whenever a tile's list changed, its trees were made again in the
frame that noticed, some 1,100 of them in a tile. That was a hitch of 30 ms on a desktop.
Trees beside houses also kept the corners of every leaf that was cut away at the wall, a seventh
of all corners of trees seen close up.

## Decision

- The trees are made by a job in steps of 200 far ones or 16 near ones. What was drawn stays
  until the job is done.
- `add_trees` in `ow-built` makes some of a tile's trees, so steps can be as small as wanted.
- After a tree is cut at a wall, its corners that no triangle has are dropped.

## Consequences

- A tree is seen to have grown, or to have changed its leaves, some frames later than before. One
  that is felled falls at once: that goes another way, as it did.
- Trees close up take up to a tenth less graphics memory where a tile has few, and look the same.
  The mesh of a tile with very many was cut in pieces already, which dropped such corners too.
