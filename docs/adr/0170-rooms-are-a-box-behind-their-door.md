# 0170: Rooms are a box behind their door

Date: 2026-12-25. Status: accepted. Changes 0159. Changed by
[0420](0420-houses-have-an-upstairs.md).

## Context

The room of a shop or an open house was the whole footprint of its building. A
block can be 40 m deep, and where the ground climbs towards the back it came up
through the floor.

## Decision

- **A room goes 8 m in from its door and 6 m to either side**, or as far as its
  building does. Partitions close it off where the building goes on.
- **`room_places` says which ground is under a room**, so that whoever puts the
  floor in lays it over that ground. The map pipeline asks it for shops and the
  server for houses, whose doors now need fewer steps.
- **A shop on a slope has steps to its door**, as open houses have, no farther
  down than the lowest corner of its building.
- **What a session puts out near its start keeps clear of buildings**: the car,
  the motorcycle, the bicycle and the crates and balls go behind the start, or
  to its other side, when a wall is in the way.

## Consequences

- The format of map tiles is as it was, but the floors in them have to be made
  again. In older tiles the ground still shows at the back of some shops.
- The floor of a shop is at most 1.05 m over the ground at its door. On steeper
  ground the slope still shows at the back.
- A large store is a small room. Nothing was sold beyond the counter anyway.
- A building with several shop doors keeps one room on its whole footprint. The
  pipeline makes none.
