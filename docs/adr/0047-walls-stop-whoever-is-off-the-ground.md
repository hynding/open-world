# 0047: Walls stop whoever is off the ground

Date: 2026-12-25. Status: accepted.

## Context

People on foot, cars and two-wheelers met walls. A jetpack, a wingsuit, a
parachute, a fall, a swing on a grappling line and an aeroplane are moved by
arithmetic of our own, which knew only the ground, the water and roofs from
above. All of them went through walls.

## Decision

- Each tick the way of someone in the air is swept as a body on foot is. At
  a wall they stop just short of it, keep the part of their motion that runs
  along it and lose the part that runs into it.
- Going into a wall faster than a person lands safely hurts as a hard landing
  does, and the flight ends in a fall. Someone reeling themselves in on a
  line takes up to 1.5 times the winch's speed with their legs.
- A surface that faces mostly up or down is a floor or a roof, and is still
  landed on.
- An aeroplane is swept as a person where its cabin is. Touching something
  at more than 3 m/s wrecks it and throws the pilot out; slower, it stops.
- A boat and the submersible are swept as a box the size of the hull. They
  stop short of a wall and keep the part of their speed that runs along it,
  and do not turn into one. A boat that runs into something at more than
  3 m/s hurts whoever is at the helm as a hard landing does.
- An adapter without shape casts has no walls, as before.

## Consequences

- `check_walls`: a jetpack is held at the wall of a house, and an aeroplane
  driven at a building ends in front of it with its pilot hurt. A boat and
  the submersible driven at a block in the sea are held by it, and the boat
  slides along it.
- The wings of an aeroplane still pass through what its cabin clears.
- The client's lead cannot feel walls, so a flier over a poor link is drawn
  up to a third of a second into one before being put back, as on foot.
