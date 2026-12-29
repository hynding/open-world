# 0471: A flight to a place rises, crosses and comes down as one move

Status: accepted
Date: 2026-12-29

## Context

Going from the globe to a street by hand takes many turns of the wheel, and a jump leaves people
without a sense of where they are.

## Decision

- A flight follows the path of van Wijk and Nuij ("Smooth and efficient zooming and panning",
  2003): zoom and way are changed together so that the picture seems to move at an even pace.
- It goes along the great circle, never under the ground, and lasts longer the more it changes, but
  only so long. A press of a key, a button or the wheel ends it where it is.
- Search, stepping in, stepping out, north up and straight down all use it.

## Consequences

- Tiles are asked for along the way. Where they come late, coarser ones are seen until they do.
