# 0338: Building by hand is panels on a grid of their own

Date: 2026-12-30. Status: accepted.

## Context

Players can break houses, dig and own things, but could not make anything that
stands. Games in which people build show that they want a few large pieces that
fit without measuring, and that what they build should be as solid as the rest
of the world: walked on, driven over, and broken.

## Decision

- **One material, three pieces.** Lumber, sold by the hardware store, goes up
  as a floor, a wall or a ramp, 2.4 m wide. The strike control (R) puts a panel
  up where the player looks, or takes the one there down and gives it back. The
  push control (Q) changes the kind. A see-through likeness shows it first:
  blue where it goes up, red where it does not, amber where one comes down.
- **A structure lies on a grid of its own**, begun by its first panel over the
  highest ground under it and turned the way the player looked. Panels put up
  near it join it. The rules are in the new core crate `ow-carpentry`, which
  knows neither the world nor the engine.
- **What stands follows from shared corners.** A panel holds if two of its
  corners are near the ground, or are those of a panel that holds; a floor
  reaches at most three floors out. What nothing holds any longer falls.
- **Only on open ground**: not on a road, in a building, on a deck, under the
  sea, or where somebody or a car is.
- **It breaks as timber does**: by a car that meets a wall, or a floor or ramp
  from below or at its edge (a car drives over one otherwise), by a blast, by a
  sledgehammer in two blows, and slowly by hand.
- **Saves keep it** (version 12), as places of grids and four bytes for each
  panel. The likeness goes with the player's status (play messages 84).

## Consequences

- A panel weighs 35 kg when it falls or is struck but 4 kg in the bag, so that
  a hut can be carried. That is play, not physics.
- Each panel is one thing sent to those near it and one solid body. There are
  at most 200 in a structure and 16 structures, both rules under `carpentry`.
- Townspeople do not walk round what is built on a pavement.
- A structure stays with the server it was built on, and is not handed over to
  a neighbouring one.
