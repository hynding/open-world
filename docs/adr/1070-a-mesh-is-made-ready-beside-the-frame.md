# 1070: A mesh is made ready for the renderer beside the frame

Status: accepted.

## Context

Since the last round of measuring, far more is made near the eye: front gardens, goods in shops,
models of street things, open homes, rocks. Making them went on beside the frame already, but what
came last did not: cutting a mesh in pieces with short indices, and packing its numbers more
tightly for the graphics card. On the desktop that took up to 17 ms of a single frame, in a browser
up to 60 ms.

## Decision

- **`RenderPort::mesh_packer` gives a plain function** that makes a mesh ready. It needs no
  renderer, so a job on any thread can call it. **`create_ready_mesh`** takes what comes of it.
  An adapter that has nothing to do beforehand keeps the defaults: the mesh is carried along
  unchanged and `create_rough_mesh` is called at the end.
- **`ReadyMesh` keeps what an adapter made in a box of `Any`**, as jobs do, so no type of a library
  crosses the port. An adapter that is handed the work of another one refuses it with an error.
- **Tiles, shops, street things and buildings that are drawn again are all packed in their jobs.**
  Cutting takes three steps a halving (`Cutting`), and packing one step a piece.
- **A conformance check** asks for the same mesh both ways and compares what is there.

## Consequences

- A frame only hands meshes over. The same bytes reach the graphics card as before.
- New code that makes a mesh in a job uses `Packing::ready_all` and hands on `ReadyPiece`s.
  `create_rough_mesh` in a frame is for small ones.
- No message, save, recording or tile changed.
