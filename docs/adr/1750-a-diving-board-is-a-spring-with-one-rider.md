# 1750: A diving board is a spring with one rider

Date: 2027-01-01. Status: accepted.

## Context

Pools had water to swim in and nothing to jump from. A board that bends under somebody could be a
body of the physics engine, but then it would feel different on each engine, and two machines would
not agree on it.

## Decision

- A board is arithmetic in `ow-games` (`springboard.rs`): how far out the rider is, how far it
  bends, and a push each time it comes up. Nothing was added to the physics port.
- Where a board stands follows from the shape of a pool (`ow-terrain`, `diving_spots_of`): the pool
  has to be long and deep enough, and a share of those that are get one. Tiles do not say it.
- One player has it at a time. Jump bounces, forward walks out and leaves it at the tip. In the air
  forward and back turn over, and how straight the body meets the water gives points from 0 to 10.
- Coming down flat hurts a little.

## Consequences

- The rules are `diving.*`. Boards are seen by everybody, as two things that are drawn and one that
  bends.
- Nobody of the town dives.
