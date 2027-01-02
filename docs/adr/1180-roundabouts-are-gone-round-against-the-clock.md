# 1180: Roundabouts are gone round against the clock

Date: 2026-12-31. Status: accepted.

## Context

The feature list asks for roundabouts (STR-06). The map has rings of streets, but traffic took them
for so many crossings with stop signs, and small ones were drawn as splinters.

## Decision

- **A stretch of a ring says so.** `Road.round` in a built tile (version 20) has the middle and the
  radius. Its line runs against the clock, seen from above, and is one way.
- **Whoever is on it goes first.** Streets that lead to it have the new junction control
  `Control::Round`: a row of white triangles, a give way sign, and nobody has to stop. A driver goes
  on when no car on the ring comes to that place within 2.2 s, or when the car that comes turns off
  before it. Cars on the ring never stop for the streets.
- **Drivers on a ring see each other along it**, by the way round and not straight ahead, and go
  round as fast as 2 m/s² of pull outward lets them.
- **A ring is drawn by distance from its middle** (`rings.rs`): the road, the kerb of its island,
  and the kerb and pavement round it up to the streets. It has no parking, no stop signs, no speed
  signs, no holes and no street lights on its inner side.
- **Driving help gives way too**: it brakes at a give way sign while somebody comes from the left.
- The sign is the model `give-way-sign`, which mods and places can use like the others.

## Left out

Roundabouts with two lanes, crossings for people on foot before the ring, and signs with the names
of streets on its corners. Without a way to go, driving help follows the ring until the player
steers off it.
