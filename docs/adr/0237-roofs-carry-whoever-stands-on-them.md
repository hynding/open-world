# 0237: Roofs carry whoever stands on them

Date: 2026-12-27. Status: accepted.

## Context

The feature list asks that people can stand on vehicles (VEH-08). Someone could climb on a
car, but it drove away from under them.

## Decision

- The server remembers which solid body is under somebody's feet and where that body was.
  At the next tick they go along by as much as the spot they stand on has moved. This holds
  for whatever moves a body: an engine, a rail or a turn. No velocity is asked of it, since
  the traffic and the trams are put where they are and have none.
- In `ow-character` the velocity of someone on their feet is over what they stand on. Off
  their feet it is over the ground, so whoever jumps on a roof comes down on it.
- `character.grip_m_s2` says how hard the floor may speed up, slow down or turn before feet
  slip on it. What is more than that they keep as a slide over the roof, and off it.
- A vehicle does not knock down whoever goes along with it.

## Consequences

- The check needs solid cars, so it runs on Rapier and Avian and not on the null engine.
- Boats, aircraft and motorcycles have no solid body and still carry only those in them.
