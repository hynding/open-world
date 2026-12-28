# 0279: What stands on a street is drawn on it

Date: 2026-12-28. Status: accepted.

## Context

Streets are drawn 8 cm over the ground, pavements 6 cm and the strip to park on 4 cm, or the
ground, whose triangles are not the street's, would show through them. People, cars and all else
stand on the ground itself. So the shoes of everybody on a street were hidden in it, and the
lowest part of every wheel.

## Decision

- A client raises what is within 90 m of the eye by as much as the street there is drawn over the
  ground, before anything of the frame is drawn, so that wheels, lights and what is carried go
  with it. At an edge it goes up or down at 0.6 m/s.
- `ow_built::laid_over_m` says how high what is laid along a road is at a distance from its
  middle. The drawing and the raising use the same numbers.
- The simulation, what is sent and what is saved stay as they are.
- Things that lie on the ground were put 8 cm higher everywhere to show on streets. They lie on
  the ground now, and are raised like the rest.

## Consequences

- Car parks, runways and drives lie 2.5 to 5 cm over the ground and nothing is raised on them yet.
- What is looked at again is only what has moved 12 cm, so that it costs little.
