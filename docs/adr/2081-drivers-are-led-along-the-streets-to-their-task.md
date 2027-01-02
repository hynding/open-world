# 2081: Drivers are led along the streets to their task

Date: 2027-01-02. Status: accepted.

## Context

A mission told a driver "1.0 km south-west". In hills with winding streets that is of little use, and the way
over a street that joins no other was no way at all.

## Decision

- Whoever drives and is more than 150 m from the one marker of their task sees the way there on the street and
  on the small map, as if they had looked for the place. What they look for themselves comes first.
- `Graph::route_towards` leads as near to a far place as the streets that are known go, if that is 200 m nearer
  than the start. `route_at` leaves a piece of street that joins nothing for the nearest within 80 m.
- Nobody is led by street to where the ground is more than 4 m under the sea.

## Consequences

With two markers, as when friends have tasks of their own, nobody is led. A way that leads only part of the way
grows as more of the town is there.
The automatic player drives the same streets to a place more than 150 m off, and no longer takes a way in a
mission that only skips a step it can do (`walk` in `ow-scenario`).
