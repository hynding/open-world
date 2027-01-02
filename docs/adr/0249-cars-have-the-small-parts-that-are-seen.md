# 0249: Cars have the small parts that are seen from behind and before

Date: 2026-12-27. Status: accepted.

## Context

A car is what a player looks at most, and its back was a flat sheet with two lamps. The
bumpers lay exactly in the plane of its ends, so they flickered with the paint.

## Decision

- A car has blinkers and reversing lamps in its lamps, a line under the lid of the boot,
  sills, wipers and an exhaust. An electric car has no exhaust.
- Its windows are lighter towards the top, as when the sky is seen in them.
- The bumpers stand 12 mm out from the ends.
- What only has one side to see is one flat panel and not a box, so that a car stays under
  the 900 triangles it had to stay under before.

## Consequences

- The blinkers are paint: the signals that light up are still lights of their own, in `earth::headlights`.
