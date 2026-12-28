# 0281: Sports grounds, playgrounds and golf courses are areas of a built tile

Date: 2026-12-28. Status: accepted.

## Context

The map has hundreds of pitches, playgrounds and parts of golf courses. They were bare land with
wild shrubs on it.

## Decision

- `PavedKind` has a kind for each game, with playgrounds, skate parks and the fairways, greens,
  tees and bunkers of golf. A tile says the kind and the outline and nothing else.
- `ow-built` works out the rest the same way for everybody: how many courts fit, which way they
  run, their lines, and what stands there (`grounds.rs`). Courts have the sizes of their rules
  and shrink to fit where the map's outline is smaller.
- Surfaces and lines are laid along the ground that is drawn, as car parks are. Nets, hoops,
  goals, backstops, fences, swings and ramps are part of the mesh of the buildings, so that they
  are solid with nothing added to the physics.
- `PavedKind::Mown` is land on which nothing grows wild: golf courses, lawns and cemeteries. It
  draws nothing. A large one is in every tile that it touches.

## Consequences

- Built tiles are version 11. Older ones still read. The new kinds need the tiles built again.
- A tile that is drawn again keeps its areas, or its nets would be lost.
- Running tracks are left out: they are rings, and an area has no holes.
