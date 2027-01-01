# 1361: What stands on docks follows from the dock

Date: 2027-01-01. Status: accepted.

## Context

Docks float: they and the boats at them are made again each time the tide has gone 3 cm. The things
along streets stand at a fixed height that is in the tile, so they cannot be put on a dock.

## Decision

- `dock_things` says what is on the docks of a tile, from the place of each dock and nothing else:
  boxes, steps, hoses, fenders, pots, nets and rope. No tile holds it, and every player gets the same.
- A thing keeps off every other dock that leads off its own or goes across it, off the ends, and off
  other things. Each has its back to the water, so the middle of the dock stays free.
- They are drawn within 70 m of the eye as copies of one mesh for each kind, which are moved with the
  tide and never made again. Boxes, steps, carts, tables and barrels are also in what one runs into.

## Consequences

- No tiles had to change for it, and a harbor with a thousand docks costs the memory of twenty small
  meshes.
- They cannot be knocked over, moved or taken away while building.
- From further than 70 m the docks are bare.
