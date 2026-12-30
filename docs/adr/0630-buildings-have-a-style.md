# 0630: Buildings have a style

Status: accepted
Date: 2026-12-30

## Context

Every house had one of four plain fronts, the same small porch and a roof that ended at its walls.
Streets of Santa Monica and the Palisades are told apart by how their houses are built: white
stucco under clay tiles, deep porches on heavy posts, long low ranch houses, white boxes with
strips of wood, and old hotels with ribs and zigzags. The map does not say any of it.

## Decision

- A building in a built tile has a style, a byte each at the end of the tile: plain, Spanish,
  Craftsman, ranch, cottage, traditional, contemporary, Art Deco or mid-century. The tile format is
  16. A tile without them, 15 and before, has plain buildings, which look as they did.
- What a style looks like is a table in `style.rs`: which wall pictures, which roof covering, how
  far the eaves reach and whether rafters show, which porch, the colours of doors, garages and
  trim, how many have chimneys and shutters. Other files ask the table and never the style.
- Four wall pictures are new: arched windows in stucco, shingles, wide windows between strips of
  wood, and ribs with zigzags. They are half as high as the others, so that the picture of all walls
  grows by half and not to twice its size.
- What stands out from a wall is geometry and only near by: eaves with boards and rafters, five kinds
  of porch, arches, shutters, strips, ribs and a coping of clay.
- Who builds a tile says which style a building is in. The game never draws one for itself, so that
  server and players agree on every door.

## Consequences

- Built tiles have to be made again to show styles. Those of before still load.
- A house that somebody gave another front has other windows, so windows broken in a game saved
  before may be other ones after it.
- The picture of all walls is 2048 by 3712 dots.
- A new style is a line in the table and its code, and a new wall picture is a function.
- What is drawn for every house of the finest tiles is kept light: a rafter is two faces and not
  five, for as beams the rafters took more memory than the rest of a street, and far tiles lost
  their detail for it. A test holds the weight of each style to a limit.
