# 0354. Streets lean with the ground

Date: 2026-12-31. Status: accepted. Goes on from 0291.

## Context

The ground is graded for roads, but its heights are up to 12 m apart, so where streets meet, bend
or run close together on a hill it still slopes from side to side. Streets were drawn level all
the same. On 3.8 % of their surface in Santa Monica the bare ground came through the asphalt, and
in tight bends people stood up to the chest in the street, since they and the cars stand on the
ground.

## Decision

- **Every street says how much it leans at each point**, as footpaths do (`Road::leans`). The
  builder of the tiles measures it across the street, lays the street over the highest ground
  under it, less 4 cm, and puts points between the others where the ground would still come
  through.
- **`Road::surface_m`** gives the height of a street at a place on it or beside it. Whatever
  stands or is painted along a street asks it: pavements, rounded corners, tree pits, street
  lights and the light under them, signs, bins, parked cars, planters, and the steps of houses.
- Railways, runways and the pieces of streets that hold a bridge stay level.

## Consequences

- Bare ground comes through on 0.8 % of the surface, a fifth of what it was, and mostly by bridges.
- The built tiles of Santa Monica are 4 % larger. Their format does not change; tiles built
  before are drawn as they were.
