# 0590: A kind of car drives as it is

Date: 2026-12-30. Status: accepted.

## Context

Saloons, hatchbacks, estates, pickups and electric cars looked different and drove the
same: one set of rules served them all, and what was solid, what was reached and what a
crash weighed were those of the saloon.

## Decision

- `CarKind` in `ow-vehicles` says what a car is. The paint it was made in decides, as it
  has decided the shape since the first shapes were drawn. The paint is saved, sent and
  handed over already, so no message, save or recording changes.
- `CarKind::rules` turns the rules of the saloon into those of the kind: size, mass,
  balance, springs, torque, grip, drag, and which axle the engine drives. A change to the
  `car.*` rules, by a player or a mod, reaches every kind in proportion.
- Each car on the server keeps the rules it was made with. Walls, fences, parked cars,
  tows, reach and crashes ask the car, not the session.
- The player's own computer takes the kind from the size of the figure and drives its lead
  by the same rules.

## Consequences

- A new kind needs a line in each table of `kind.rs`, a mesh, and paints of its own.
- Repainting is not offered. If it ever is, the paint a car was made in has to stay in its
  look, as it does for soot and dents now.
- Anything that needs the size or mass of a car takes `CarUnit::made`, never the session's
  `car_rules`.
