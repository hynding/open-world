# 0870: What a mesh weighs is what the graphics card holds

Date: 2026-12-30. Status: accepted.

## Context

On Wilshire a browser tab used 287 of the 288 MB it may keep of tiles, and the
town was as coarse as it can be drawn. Every new detail made streets coarser.
A corner of a house took up to 44 bytes, more than its place, direction and
colour need, and the budget counted by a rule of its own.

## Decision

- `MeshPacking` in `ow-port-render` works out from a mesh how it is laid out:
  colours in 4 bytes unless brighter than white, texture coordinates in 4 when
  they stay in one picture, indices in 2 up to 65,535 corners. Adapters lay
  meshes out by it, and the layers count bytes by it.
- `RenderPort::create_rough_mesh` takes how far a corner may move, in metres.
  An adapter may then keep positions in 8 bytes. An adapter that does not
  just makes the mesh.
- Tiles allow 5 mm at level 15 and double that for each coarser level.
- Meshes of more than 65,535 corners are cut into several (`split_mesh.rs`),
  beside the frame, like the rest of the work on a tile.
- The more detailed look of tiles close by is counted by what it weighs. Before,
  a fixed reserve stood for it.

## Consequences

- With record 0871 and 0872, tiles on Wilshire take 233 MB instead of 307, and
  the town is drawn with more detail (4.05 instead of 6.00 times as coarse).
- What must not move against something else by 5 mm uses `create_mesh`.
- A new adapter lays meshes out by `MeshPacking`, or reports less than it holds.
