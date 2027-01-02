# 1851: Outdoor steps climb with the ground

Status: accepted
Date: 2027-01-02

## Context

Flights of steps were drawn as footpaths that slope, as steep as 30 degrees.

## Decision

- A road of a tile may be `steps`. Its treads are worked out from its line and its heights alone,
  on servers and clients alike: where the ground has come up as much as a step is high (17 cm at
  most) the next tread begins. Steep ground has steps close together and gentle ground landings.
- Treads are over the ground all along, so that no hill comes through. Where the first is high over
  the ground a lower one goes before it.
- There is a wall on both sides, and a rail on each from half a metre of climb on. Both end where
  another way meets the steps, and the steps end before a street.
- Steps are in the solid mesh as they are drawn. Whoever has no body in the physics engine, such as
  townspeople and pets, stands at `step_height_m`.

## Consequences

- Steps that climb less than 12 cm stay paths with nothing on them but a slab.
- Nothing is sent and nothing is saved.
