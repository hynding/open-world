# 2041: Light at doors and shops is laid on

Date: 2027-01-02. Status: accepted.

## Context

After dark only the nearest six street lamps and four shops had a real light. Every other front of the town was
evenly dark, and no house had a lamp at its door. More real lights cost every pixel time.

## Decision

- A house has a lantern beside its door, where neither a window nor the end of its wall is in the way
  (`HouseDoor::lantern_m`). Nearly three in four are lit at night.
- `shine_mesh` lays the light of lanterns and of shop windows over walls, steps and ground as a mesh whose corners
  are the more opaque the brighter it is. `SkirtingLayer` makes it together with the shade at the foot of walls,
  within 110 m, on the ground as it is drawn, and shows it while the quarter has power.
- The pool under a street lamp is half as wide again and thinner, with a brighter light: what it lies on is
  still seen through it.

## Consequences

Such light falls on walls and ground only, not on people or cars. A broken or open house has none.
