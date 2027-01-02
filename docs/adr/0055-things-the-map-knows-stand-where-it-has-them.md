# 0055: What the map knows to stand along a street stands where the map has it

Date: 2026-12-25. Status: accepted. Adds to 0052.

## Context

Everything along the streets was made up (0052), bus stops included. The map
release in use has bus stops, benches, letter boxes, litter bins, drinking
fountains and bicycle stands. It has no traffic lights, stop signs, street
lamps, hydrants or parking meters.

## Decision

- A built tile lists what the map knows to stand in it: a kind, a place and
  the height of the ground. This is version 4 of the format. Older versions
  still read and have none.
- `fittings` puts those first. One that the map has in the road or on the
  pavement goes in line with the rest on the pavement, since the map often
  marks a stop on the road's own line. One further off stays where it is.
  Either faces the nearest road within 12 m.
- One inside a building or a tree is left out.
- A tile with any bus stop on the map has none made up. Others are not made up
  within 120 m of one of their kind on the map, since the map has them in some
  streets and not in others.
- There are three new kinds: a bus stop's sign, a drinking fountain and a
  bicycle stand. A stop has a shelter only where the map says so.
- Their numbers begin past those of the things made up, so a save's list of what
  is down still fits.

## Consequences

- Traffic lights and stop signs are still worked out from the roads (0035).
- Tiles must be rebuilt to have them.
- Nobody drinks, locks a bicycle or waits for a bus yet.
