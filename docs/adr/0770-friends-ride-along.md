# 0770: Friends ride along with whoever drives

Date: 2026-12-30. Status: accepted.

## Context

A vehicle had one player in it. Townspeople could be taken along, and friends could not:
one drove and the other walked.

## Decision

- **A friend of whoever drives gets in with E** while the vehicle is slow enough to get out
  of. Friends are those in one group who do not keep each other away. Strangers cannot get in.
- **Seats go by the vehicle.** One in a sports car, pickup, van or box truck and three in any
  other car; three in a boat or helicopter; one behind the rider of a motorcycle or jet ski, in
  an aeroplane and in a submarine. None on what is ridden alone.
- **Whoever rides along is carried like somebody on a bus.** They have no part in how it goes,
  and get out with E when it is slow, on the right first, or into the air from an aircraft.
  They are seen on a motorcycle or a boat and are out of sight in a car.
- **They stay in it across servers.** The one they are handed to is told the private number of
  whoever drives, and gives them their seat once both are there.
- A crash shakes them as much as whoever drives.

## Consequences

- `PlayerActivity::Passenger` is new, and `Handover::rides_with`: play messages are format 90
  and server messages format 17.
- `PlayerStatus::follow` names the vehicle, so a client looks at it as for whoever drives.
- Hired people take the seats that friends leave free.

## Left out

Changing places at the wheel on the way, shooting or throwing from a seat, and people in the
seats of a car being seen through its windows.
