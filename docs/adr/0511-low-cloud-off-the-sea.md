# 0511: Low cloud off the sea is a deck with an edge and a top

Date: 2026-12-29. Status: accepted.

## Context

The marine layer is what this coast is known for: a flat deck of cloud that comes in over
night, lies between the hills and burns off by noon from inland outward. It was a grey sky over
the whole map, as high as any other cloud, which nobody could climb out of.

## Decision

- `LowCloud` in `ow-weather` is the deck as three numbers: how far inland its edge is, and the
  heights of its underside and its top. It comes in and goes out over hours around the spans of
  the day's plan that have it. In fog the underside is on the ground and the top is low.
- Under it the sky is grey and the air cool; within it one sees some 200 m; above it the air is
  clear and warmer than on the beach. What the weather is called follows: low cloud, fog, clear.
- The client draws it (`earth/low_deck.rs`): a grey ceiling from below, and from above four thin
  sheets with billows, so that a hillside goes into it little by little. It draws the edge from
  the same outline of the coast.

## Consequences

- Fog is no longer everywhere on a foggy day: it lies at the coast and in the low canyons.
- The deck does not follow valleys: behind hills higher than its top it lies as far inland as it
  does elsewhere.
- From within it nothing is drawn but haze.
