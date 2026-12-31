# 1112: Speed limit signs stand where traffic is told its speed

Date: 2026-12-31. Status: accepted.

## Context

The police stop drivers who go too fast, but no sign said how fast is allowed. The map tiles have
neither the signs nor the limits.

## Decision

- `speed_limit_mph` gives the limit of a kind of road, from the speeds that traffic keeps: 60 on
  motorways, 35 on main roads and 30 on lesser ones. Streets of houses have no signs.
- `speed_signs` puts one about every 450 m on each side, clear of other roads, trees, street
  lights and the ends of the road. It is worked out from the tile, so everybody has the same.
- Those on motorways are larger, and slip roads have none.
- They are part of the mesh of the street, like the signs with street names.

## Consequences

- They are ours and not the real ones: neither where they stand nor, everywhere, what they say.
- They cannot be knocked over.
