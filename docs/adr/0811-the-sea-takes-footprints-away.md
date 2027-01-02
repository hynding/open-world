# 0811: The sea takes footprints away

Date: 2026-12-30. Status: accepted. Changes the last line of 0530.

## Context

Record 0530 let waves run up the sand, and prints under them stayed as they were.

## Decision

- A mark on the sand knows how high its place is over the sea. Ten times a second the client
  asks the same `Swash` that draws the waves where the water stands there.
- Under water a mark is not drawn. Each wave that goes back leaves 30 % of it, and one with
  less than a tenth left is gone. A rising tide takes those it reaches at once.
- Prints on sand that a wave has wetted in the last 24 s are darker, since that sand is dark.
- Other people and dogs leave prints on the beach too, the eight nearest within 30 m.

## Consequences

- Prints are drawn by each client by itself, as before; two players may see other old ones.
