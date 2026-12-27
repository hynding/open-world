# 0262: Boats have a deck to stand on

Date: 2026-12-27. Status: accepted.

## Context

People could stand on the roof of a car, a bus or a tram and be carried along (0237), but a
boat was only a picture: a swimmer went through its hull, and whoever left the helm was put
into the sea. The feature list asks for standing on vehicles (VEH-08).

## Decision

- A motor boat has a kinematic body of two boxes, its hull and its narrower bow up to the
  deck, which is put where the boat is at every tick. What already carries people on cars
  carries them on it, whoever steers.
- A swimmer beside it climbs aboard by jumping, as onto a mole.
- Whoever leaves the helm stands up on the deck. The way into the water is over the side.
- The boat itself is swept against the world only up to just under its deck, and not against
  its own body, so that it does not run into those who stand on it.
- Where the physics adapter has no collisions there is no body, and leaving the helm puts the
  player into the water as before.

## Consequences

- `check_boat_deck` climbs aboard, stands on the swell, sails, stands up and walks off.
- An aeroplane or a helicopter that stands empty is solid as well: its body and tail, its wing
  and its floats. Whoever gets in finds no solid of their own in the way.
- Dinghies and jet skis have no deck: they are too narrow to stand on.
