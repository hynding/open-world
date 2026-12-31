# 1110: Townspeople ride the big wheel

Date: 2026-12-31. Status: accepted.

## Context

The other rides of the pier work out from the clock who sits in them (0401). The big wheel is
turned by a motor in the physics engine and stops when a player calls a car, so where its cars
are does not follow from the clock.

## Decision

- The server says who sits where: two bits for each car and two for the line, sent with the
  state of the wheel (`ow_assembly::wheel_parties`). Play messages are version 106.
- The operator stops the wheel for a party about every 25 s at the hours at which the other
  rides have people, and lets each off after about 3 minutes (rules `wheel.townspeople_share`,
  `wheel.ride_s`, `wheel.stops_every_s`).
- Players are given empty cars only.
- Who the people are and how they look is worked out by the client from the car's number, as on
  the other rides.

## Consequences

- Everybody sees the same people, and somebody who joins sees them at once.
- The wheel stops more often than it did, also for a player who rides it.
- They cannot be talked to or pushed.
