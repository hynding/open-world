# 1321: Meshes come ready for the renderer from an errand

Status: accepted
Date: 2027-01-01

## Context

Helpers build the meshes of tiles, and the page packed them for the renderer. That was another second
of its one thread while a street loaded.

## Decision

- `RenderPort::mesh_sender` says how a ready mesh is turned into bytes and back. The errands for
  terrain and built tiles use it when they are asked to, and bring ready meshes.
- A mesh the renderer can not send so, and every mesh of a tile with a hole in the ground, comes as
  it was built and is packed by the page as before.

## Consequences

- If a hole opens while the errand is out, the tile comes without it and is made again, as it was
  already when a hole opened in a tile that was being made.
- The bytes are no format: both ends are always the same build.
