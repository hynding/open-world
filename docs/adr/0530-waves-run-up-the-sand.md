# 0530: Waves run up the sand and leave it wet

Date: 2026-12-29. Status: accepted.

## Context

A breaker came in to the edge of the still water and was gone. The sea met the beach in a
line that did not move, and the sanderlings of record 0322 ran from waves nobody saw.

## Decision

- `ow_ocean::Swash` says how high up the sand the water's edge is at a place and a second:
  up fast, back more slowly, once for each breaker of `SurfRules`. How far follows from the
  height of the waves and the time between them, by the formula of Stockdon and others
  (2006). Each wave gets as far as it draws, and in lobes along the shore.
- The client draws it on the strand within 150 m of the eye: a thin sheet of water with foam
  at its edge, over sand that is dark and shines where a wave has been and dries over the
  next two or three. The mesh is made of squares of the drawn ground, a metre wide near by
  and three further off, cut where the edge of the water runs.
- It comes when the breakers do. The client learns their beat from the ones it is shown, so
  no message says it. Without any it goes by the clock alone.
- Waves run up only where the open sea lies before the shore, not in a harbour or a pond.
- The sanderlings keep just ahead of the water that is drawn.

## Consequences

- Nothing is sent, saved or recorded, and nobody is moved or made wet by it.
- Rules a server sets for its surf other than the usual ones are not known to the client,
  whose waves then keep another time than the breakers.
- Footprints are not washed away. (They are since record 0811.)
