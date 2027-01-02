# 1820: Ramps join the floors of a garage

Status: accepted
Date: 2027-01-01

## Context

The map knows garages with several floors only as an outline and a number of floors. They were
drawn as open slabs: no way up, no bays, no cars and no wall at the edge.

## Decision

- `ow_built::lay_car_ramps` works the ramps out from the outline when a tile arrives, as
  `begin_sites` does. Nothing is added to the built tile format.
- Floors are joined by straight ramps along one side, one above the other, each with a strip cut
  out of the floor over it. A garage too small for a car to turn round at both ends keeps its
  slabs as they were.
- No column stands and no bay is painted where cars turn round or on the lane from the edge. Every
  floor has a low wall about it, and bays with cars like a car park in the open.
- What is parked on a floor stands on that floor (`ParkingPlace::on_floor`), since the height of
  the ground knows nothing of decks.

## Consequences

- 56 of the 63 garages with several floors in the tiles of the first town get ramps, 199 in all,
  worked out in a quarter of a second.
- The traffic does not drive into garages: its lanes end at the street.
