# 1042: What a place may hold is counted by weight

Date: 2026-12-31. Status: accepted. Changes a limit of 0950.

## Context

All mods of a world together may put up 8,192 pieces. A simple solid is a dozen triangles or a
few more, a model of the library up to 3,000, so counting both as one would let a place grow
far too heavy to draw.

## Decision

- A piece has a weight: 1 for a solid, and one for every 100 triangles, rounded up, for a model
  of the library. The limit of 8,192 is on the weight.
- The editor and the server count the same way, so no place can be built that is then refused.

## Consequences

- Places made before weigh what they had in pieces, and all still fit.
- A place of the heaviest models ends at some 270 of them, before the 200 places of one mod are
  reached twice.
