# 0521: Whoever is stuck has themselves put on open ground

Date: 2026-12-29. Status: accepted.

## Context

With walls, vehicles and other players that move, somebody will end up where they cannot get
out of. Starting again was the only way, and on a server not even that helped.

## Decision

- **The phone has a line for it**, "I am stuck", which is always there. Whoever chooses it keeps
  still for five seconds and is put on the nearest open ground, with the car they are in.
- **The wait and the short way are what keep it from being a trick**: it does not outrun anyone,
  and it leads nowhere worth going. It is refused where moving is not the player's to decide, as
  while they ride something, are knocked down or have a rope on the car.
- **The game says that it is there** when somebody pushes in vain to all sides, or lies in a car
  on its roof.
- **A place that is no number, or far off the world, is put right without being asked.** One bad
  value in the physics would otherwise spread to everything that touches it.

## Consequences

- `check_stuck` puts a player and a car in a closed pen and gets them out, on every engine.
