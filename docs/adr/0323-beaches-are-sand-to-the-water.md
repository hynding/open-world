# 0323: Beaches are sand down to the water

Date: 2026-12-29. Status: accepted.

## Context

A pixel of the picture from above is 10 m wide. Where a beach meets the sea it is part sand and
part water, which together look olive green. So a green band lay along every beach, and the
client grew tufts of grass on it.

## Decision

- As a client reads a tile's picture, ground up to 3 m above the ellipsoid (fading out to
  3.8 m) within 100 m of the open sea takes the colour of dry sand where it is greener than
  sand, if there is bright sand within 40 m of it. The wet sand of the tide is laid over that.
- Without bright sand near, green stays, so lawns by a harbour are still lawns. At the edge of
  a tile that shows some bright sand, there is taken to be more in the next.

## Consequences

- Tiles stay as they are. Reading a tile of the coast takes a little longer.
- Grass goes with the green, for it is grown by the same picture. Wild plants placed by the map
  of land cover stay, and a few stand low on the beach.
- A lawn that lies low beside a beach is taken for sand.
