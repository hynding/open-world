# 0044: Parked cars are worked out from the roads and wake when wanted

Date: 2026-12-25. Status: accepted.

## Context

Residential streets had no cars standing in them, and the only car a player
could drive was their own. The map does not say where cars are parked. A
car with working springs costs a physics body stepped every tick, so a
street full of them cannot all be like the player's.

## Decision

- `ow_built::parking_places` lays places nose to tail along both sides of
  residential streets, facing the way the traffic goes, and leaves out any
  against a tree, a building or a street light, across a side road or a
  shop's door, or near a junction. `ParkingRoom` answers the same for what
  is over the edge in the next tile. Like street lights, the places are
  worked out from the tile and not stored in it.
- The rule `traffic.parked_share` says how many places have a car in them.
  Which ones, and their colours, follow from the tile and the place, so they
  are the same every time.
- A parked car is drawn within 150 m of a player and is a still body within
  45 m. It becomes a car like the player's own when a player gets in, or
  just before a moving car touches it, so that it is shoved and damaged like
  any other. At most 16 are awake from being run into.
- Getting into one is getting into someone else's car: the prompt says "Press
  E to take this car", and it draws the law's attention by the rule
  `law.take_car_heat`. It is offered after everything else in reach, since
  there is a car outside most doors.
- A place whose car has gone stays empty for the session. A car from the
  kerb left with nobody in it far from every player is taken away.
- People on residential streets walk on the far side of the parked cars.

## Consequences

- Cars are where a street would have them, not where they are, and none are
  in car parks or on main roads.
- A save does not keep which cars were taken: the street is full again when
  the session is carried on. The first car of the session is the one saved.
- Two servers that share an edge each put out the same parked cars, but a
  car taken on one is still parked on the other.
- Motorcycles, boats and aeroplanes strike a parked car as they do a wall.
