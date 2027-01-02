# 0294: Fences, garden walls and hedges have a picture

Date: 2026-12-28. Status: accepted.

## Context

With fences between the back yards there are tens of thousands of them in sight, and each was
a box of one colour. Modelling boards would cost more triangles than the houses do.

## Decision

- `ow_built::cladding` paints one picture of 256 by 512 points with boards, plaster and
  leaves, worked out in code from fixed numbers as the pictures of walls are. It is grey: the
  colour of a fence stays in its corners, made lighter by what the picture darkens.
- Fences, garden walls and hedges are drawn with a material of their own that has it, and are
  still one mesh for a tile. What has no picture, such as posts and chain links, points at a
  plain spot of it.

## Consequences

- A tile with fences has one more thing to draw, and no more triangles.
- The picture shows no wear, and all fences of a sort have the same boards.
