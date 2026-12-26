# 0024: People stand in a walker's way

Status: accepted, 2026-12-19.

## Context

A player on foot walked through the people on the street. Cars knock
people down and a push sends them over, but a walker met nothing.

## Decision

- **Everyone on their feet is an upright round thing as wide as a
  player** to a player on foot. A walker is stopped where the two would
  touch and slides round, as against a wall (`Blocked::by_disc`). It is
  worked out here, the same on every physics adapter, and added to
  what the adapter finds in the way.
- **Someone on the ground is stepped over.**
- **A walker who is already too near** may not go further in and is
  free to back out, so nobody is ever held.
- `conflict.solid 0` lets players walk through people as before.

## Consequences

- People still stop for a player ahead of them and do not walk round;
  a player who stands in a doorway of the pavement holds them up.
- Someone running from something does not stop for a player and may
  run into them; the player can step away.

## Not yet done

- People solid to each other, to the dog, and to players in the air or
  the water.
- A walker shouldering someone aside, and people stepping round.
- Bodies in the physics adapter for people, so that thrown things and
  the grappling line meet them.
