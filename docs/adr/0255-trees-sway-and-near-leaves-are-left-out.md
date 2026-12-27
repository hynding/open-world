# 0255: Trees sway, and leaves right before the camera are left out

Date: 2026-12-27. Status: accepted.

## Context

Wild plants and grass moved in the wind and the trees of a town stood stiff beside them.
Since crowns are made of leaves, the camera behind a player may stand among them, and one
leaf could fill half the view.

## Decision

- The alpha of a tree's colours says how freely each vertex moves, as it does for wild
  plants: the square of its height up the tree, and more for taller trees. Stumps, burnt
  trunks and hedges do not move.
- `MaterialDesc::clear_within_m` is new in the render port. What is nearer the camera is left
  out, thinned out from twice as far. Trees, hedges and wild plants use 1.3 m. A renderer that
  cannot do this draws all of it.
- Wild shrubs and trees have the picture of leaves too, over a dark inside.

## Consequences

- Shadows fall from where a tree stands in still air, as those of wild plants do.
- The solid trunk does not move. The foot of the tree, where players meet it, barely does.
