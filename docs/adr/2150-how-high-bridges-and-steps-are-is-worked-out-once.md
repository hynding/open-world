# 2150: How high bridges and steps are is worked out once for a tile

Date: 2027-01-02. Status: accepted.

## Context

Everybody who walks and drives asks in every step how high the ground is under them, and bridges,
the slabs that lead onto them and flights of steps may lie above it. Since slabs lead onto bridges,
each question went through all roads of up to four tiles and found the ends of every bridge again.
On a dense tile one question took 1.7 µs, and 80 ms of every second of play went there.

## Decision

- `ow_built::RaisedWays::of(tile)` finds the decks, slabs and steps of a tile when it arrives, each
  with the box on the map that it lies in. `height_m` looks only at those whose box holds the place.
- The ground keeps one with each tile (`BuiltWork::raised`). Nothing else asks a tile for the height
  of a deck.

## Consequences

- A question takes 0.14 µs. At 438,366 places on and beside the bridges and steps of 3,069 tiles the
  answers were the same to the bit.
- A tile takes at most 0.09 ms longer to be made ready.
- A new kind of way above the ground is added to `RaisedWays`, with its box.
