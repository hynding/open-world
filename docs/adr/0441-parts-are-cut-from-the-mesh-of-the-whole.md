# 0441: Parts are cut from the mesh of the whole vehicle

Date: 2026-12-29. Status: accepted.

## Context

A part that has come off has to look like the one that is missing: same colour, same shape,
same size. Six kinds of vehicle with up to twelve parts each would otherwise be some fifty more
meshes to keep in step with the ones they are part of.

## Decision

- Whoever builds the mesh of a vehicle marks which stretches of it belong to which part, as
  it builds them. The whole vehicle comes out as it did before.
- To draw a vehicle that is not whole, the marked stretches are taken out, or turned about
  the part's hinge if it hangs loose. A door hangs open, a hood gapes, a bumper droops.
- To draw a part that lies in the world, everything else is taken out and the part is moved to
  its own middle.
- What is behind a part is drawn only when the part is missing or loose: the engine under
  the hood, the space in the trunk, the cabin behind a door.

## Consequences

- A whole vehicle costs what it did, in triangles and in time.
- Each set of loose and missing parts is a mesh of its own, made when it is first seen, as
  dents are.
- A new part needs a mark in one mesh and a line in `ow_vehicles::parts`, and nothing else.
