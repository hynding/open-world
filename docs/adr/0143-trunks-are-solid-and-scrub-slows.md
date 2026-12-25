# 0143: Trunks are solid and scrub slows people

Date: 2026-12-25. Status: accepted.

## Decision

- **A wild tree stands among the things that can be run into**, with the
  map's trees and street lights: a solid trunk within 30 m of a player or a
  car, taken away beyond 45 m. The server works the trees out from its own
  tiles, one cell in a look and a look every third of a second. No trunk
  appears where a car stands.
- **It gives way by the same rules as a tree of the map.** A slender one
  comes down in pieces and costs the car some of its speed; a stout one stops
  the car. It is kept in the damage book under its cell, which is finer than
  any tile of the map, and its number there, which is the same at every
  detail. So it stays down when the land is left and come back to, in saves,
  and for every player. Clients draw a stump.
- **Scrub above 0.6 m slows whoever is on foot in it**, by up to 55 per cent
  for scrub of 2.4 m and more. The client hears of it as it does of an
  injury, so that it leads by the same pace.
- `check_thicket` walks at a tree and through scrub, drives a car into a
  slender tree, and walks again with wild plants off, on any physics adapter.

## Consequences

- At first wild trees could not break. A car that met a slender one was
  wrecked, which the check of felled trees found on Avian.
- If the land's shape or its streets change in newer tiles, a felled wild
  tree is still known by its place in its cell.
- A driver's own screen does not foresee trees, wild or mapped, or walls: on
  a slow link the car goes on for a moment and is then put back.
- Vehicles pass through scrub unhindered.
- Clients of a server see every tree that stops them only while both have the
  same tiles.
