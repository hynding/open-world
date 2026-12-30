# 0791: Look on the map first, and in metres second

Status: accepted.

## Context

To find the road by a door, each point of each road of the tile was turned into metres east and
north, for each door. That is a few sines and roots for thousands of points, to throw nearly all
away. Finding the paving before the shops of one busy tile took a quarter of a second this way, in
a frame.

## Decision

- **`Nearby`** is the square on the map around a place. Whether a point, a line or an outline can
  come into it takes a few comparisons of degrees. It is 2 % and 10 cm wider than asked, so nothing
  near is missed, and what it lets through is still measured as before.
- **The streets of a tile keep the bounds of each 16 stretches in a row**, which are mostly of one
  road, and pass over most of a town at once. Their order stays, for of two as near the first wins.
- **A first look never decides.** It only leaves out what the exact test would have.

## Consequences

- The doors, garages, front paths, drives, paving, bins, letter boxes, house numbers, mail stops,
  tables and fittings of all 3,069 tiles of the region come out the same to the last bit as before.
- For those tiles together: paving before shops 11.1 s, now 0.8 s; mail stops 7.0 s, now 1.2 s; bins
  3.9 s, now 0.8 s; house numbers 4.4 s, now 0.7 s. The longest single one went from 143 to 7 ms.
