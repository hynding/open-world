# 1930: A road leads onto a bridge over a slab

Date: 2027-01-02. Status: accepted.

## Context

A bridge ends where the map says, and there the ground falls away to whatever the bridge is over.
The heights of the ground are up to 12 m apart, so that before the end it lies lower than the
road that is drawn there. What one sees is a street that goes on level; what one meets is the front
of the deck, up to 2 m high. In a large city a car stopped dead at about 2,000 places.

## Decision

- **Every road that goes on from the end of a bridge begins with a slab**, as real ones do: the
  deck runs on for 15 m, whether the road goes on itself or another one does from there.
- **The far end of the slab goes down into the ground**, 1.4 m over 7 m. Where the ground is as high
  as the road nobody sees it, and where it still lies lower it is a ramp.
- **The slab is part of `bridges_mesh` and of `deck_height_m`**, so that it is drawn, solid and
  walked on everywhere without more being said. It follows from the tile, which has not changed.

## Consequences

- No tile format changes. Who asks for decks gets slabs too.
- A slab ends at the edge of its tile: one that a bridge close to the edge needs in the next tile is
  missing there.
- A road that passes far under or over the end of a bridge is not led onto it.
