# 0274: Roofs on posts and garages for cars are open at the sides

Date: 2026-12-28. Status: accepted.

## Context

The map says of some buildings that they are only a roof, or that cars are parked in them. We
drew walls and windows round all of them, so a gas station was a shut box with nowhere to fill up.

## Decision

- The pipeline reads the class that the map gives a building. A roof or a car port becomes one
  slab on posts, and a large building for parking one slab for each of its floors. Both are the
  deck that a pier already is, so they are solid, drawn and walked under as decks are, and
  neither engine needs anything new.
- The lowest slab leaves at least 2.4 m of room over the highest ground under it.
- A roof on posts within 45 m of a gas station of the map is over its pumps. It gets a coloured
  edge, and pumps stand under it in rows. A pump is a new kind of fitting.
- The ground under and round the roof of a gas station is a new kind of paved area, the
  forecourt: concrete with nothing painted on it. Built tiles have it from format version 8.
- The ground under a garage is another from version 9. It has bays as a car park has, between
  the posts, and cars stand in them.
- A small garage of a house stays a walled building.

## Consequences

- Built tiles must be made again to have them.
- Garages have no ramps, so cars stand only on the lowest floor.
- The colours are ours; no brand is shown.
