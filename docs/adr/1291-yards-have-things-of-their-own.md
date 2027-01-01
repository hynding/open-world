# 1291: Yards have things of their own

Date: 2027-01-01. Status: accepted. Adds to 1212.

## Context

Behind and before the houses lay nothing but lawn and hedges. No map says who has a trampoline.

## Decision

- What stands outdoors away from the streets is one list, `OutdoorKind`: a row of a table for each,
  with its name, weight, colour, model and the few boxes it is from afar. A street's things and these
  are both `FittingKind`, so that they are solid, fall when struck, and can be moved or taken away
  while building, with no code of their own.
- `yard_things` says what is in the yards of a tile, from the place of each house and nothing else:
  up to three things behind it and one before it, clear of the ways to its doors and its garage, of
  roads, trees, fences, other buildings and one another.
- It is asked when tiles are made, not when they are read, because only then is the height of the
  ground behind a house known. Tiles keep the way such a thing faces in one byte.
- Low and small things have no boxes: they are seen from as near as their models are drawn.

## Consequences

- Built tiles are version 21, and older ones still read, with empty yards.
- The busiest tile has 400 such things, whose boxes are 10,100 corners of its mesh.
- A house whose yard crosses the edge of a tile keeps what stands on its own side.
