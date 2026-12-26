# 0022: The bicycle

Status: accepted, 2026-12-19.

## Context

The decision log puts activities in phase 5, cycling among them. The
motorcycle already follows the ground, leans into turns and stops at
walls and deep water.

## Decision

- **A bicycle moves as the motorcycle does, on its rider's legs.** It
  is the same arithmetic (`ow_vehicles::Bike`) given other numbers
  (`BicycleRules`, rules under `bicycle`): the mass of a rider and a
  cruiser, a rider's power in place of an engine's, weaker brakes and
  thin tyres.
- **Two efforts.** At ease the rider puts out `bicycle.cruise_w`;
  holding the sprint control puts out `bicycle.sprint_w` and spends
  stamina as sprinting on foot does. A winded rider is back at ease
  until they have their second wind (`Character::exert`).
- **Hills matter**: a rider at ease is slow uphill and coasts down
  faster than they pedal up.
- **One is parked near where a session starts** (`bicycle.present 0`
  leaves it out), by the motorcycle. Getting on and off, braking, walls
  and water are the motorcycle's.

## Consequences

- It is drawn as the motorcycle's stand-in at a bicycle's size and in
  another colour; the rider's legs do not turn.
- A rider gets their breath back on a motorcycle no faster or slower
  than before: only the bicycle touches stamina.

## Not yet done

- Gears, standing on the pedals, a bell, a lock, a basket, a bike rack.
- Cycle lanes in the street data, and people on the street who cycle.
- Falling off other than at a wall, and a kerb or steps underneath.
