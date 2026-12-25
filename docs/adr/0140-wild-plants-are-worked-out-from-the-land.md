# 0140: Wild plants are worked out from the land

Date: 2026-12-25. Status: accepted.

## Context

The map has trees along streets and in parks and says nothing of what grows
on the hills, in the canyons or on the beaches, so they were bare. There are
tens of thousands of plants within a kilometre of a walker. Stored in tiles
they would weigh more than the terrain does.

## Decision

- **A core crate, `ow-ecology`**, stands after `ow-weather` and before
  `ow-session` in the order of layers. It knows 25 native and naturalised
  kinds of plant and six communities: dunes, coastal scrub, chaparral,
  grassland, oak woodland and creek sides.
- **The ground says what grows.** Height, slope, which way the slope faces,
  how far the place lies in a hollow and how far the sea is choose the
  community. Slopes that face north and hollows carry woodland, dry slopes
  carry scrub, and creeks carry sycamores and willows.
- **Each plant follows from its cell's address**, a tile of level 17, so
  every machine has the same plant in the same place with nothing stored and
  nothing sent. The runtime reads the ground for the client and the server
  with the same code (`wild.rs`).
- **People keep their surroundings clear.** Nothing grows within 30 m of a
  building or on a road, nor on level ground with buildings about, which is
  lawn, yard and park. Beaches are the exception.
- **Three amounts of detail**: everything with leaves and flowers near by,
  shrubs and trees farther off, and only what stands above the rest at the
  greatest distance. Each cell is one mesh and all share one material.

## Consequences

- A change of the rules in `ow-ecology` moves plants, and a client and a
  server of different versions would disagree on where trunks are. The play
  message version keeps them apart.
- Golf courses and large lawns with no building near are taken for open
  land: the tiles do not say how land is used.
- What grows is right for coastal southern California. Another region needs
  its own communities.
