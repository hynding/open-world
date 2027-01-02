# 0712: The badly hurt are fetched, players too

Date: 2026-12-30. Status: accepted. Follows 0187.

## Context

A player with no health left lay where they were for good: nothing gave them any
back, and even "I am stuck" was refused. Somebody hit by a car at 60 km/h got up
after a few seconds, while one who had fainted got an ambulance.

## Decision

- **Whoever a vehicle hits at 11 m/s (40 km/h) or more stays down** until an
  ambulance crew has looked after them, if a road leads there. Up to three calls go
  on at once.
- **A player with no health left lies there and can do nothing.** An ambulance comes
  for them as for anybody, and its crew brings them to the nearest hospital, where
  they are well again. Where no road leads they are found after 75 s all the same.
- **Nobody has to wait**: the use control wakes them in the hospital at once.
- **Another player can help them where they are** with first aid, for nothing, and
  they come round with about a third of their health.
- **The hospital charges $400, or what the player has** if that is less. It never
  leaves anybody in debt, and takes nothing that is carried.
- **Nobody dies**, townspeople or players.

## Consequences

- A world gives its hospitals in `PlayConfig::hospitals`. With none, or none in the
  part of the world a server has, a player comes round where they are.
- The amounts and times are in the `emergency` rules.

## Left out

Being carried to the ambulance and riding in it, time passing in hospital, and
lifeguards who fetch players out of the water: they too wake in the hospital.
