# 0661: Paving asks only the streets before the building

Status: accepted
Date: 2026-12-30

## Context

The ground between a shop and its pavement is paved by asking, for each piece of each wall, which
street lies straight ahead. All streets of the tile and its neighbours were asked. In the busiest
tiles that took half a second on one thread, in one frame, and a parade or a walk past shops
stopped for it. A wall shorter than two centimetres, of which real footprints have some, was not
allowed for and ended the game.

## Decision

- For each building the streets that come within paving distance of it are picked out first
  (`Streets::within`), and only those are asked.
- A stretch of street is turned down before its square root is taken, if it is not met at all.
- Walls too short to be paved are not asked about.
- The place asked about stands in from the ends of a wall by a centimetre, or by half the wall if
  that is less.

## Consequences

- The paving is the same to the last bit in all 2,304 tiles of the region that have any (55,791
  pieces). The slowest tile takes a quarter of the time it took.
- One tile is still paved within one frame.
