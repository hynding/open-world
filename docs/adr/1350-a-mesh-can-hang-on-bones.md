# 1350: A mesh can hang on bones, and the runtime says where they are

Status: accepted
Date: 2027-01-01

## Context

People in the game are made of stiff parts, each an instance of its own. A figure that was made
elsewhere is one skin over a skeleton, and drawn in parts it would tear at every joint. Nothing in
the render port could bend a mesh.

## Decision

- **The render port gets `create_boned_mesh` and `set_instance_bones`.** Each corner names up to
  four bones and how much it goes by each. The bones of an instance are plain transforms from the
  origin of the instance, given anew when they move. There is no skeleton in the port: what hangs on
  what is known to whoever asks.
- `RenderCapabilities.bones` says whether a renderer bends meshes. One that does not refuses a boned
  mesh, and whoever draws people then draws them in stiff parts as before.
- **The animation is the runtime's**, not the library's. The joints that the stiff parts turn about
  are worked out already, for walking, swimming, driving and all else, and they turn the bones too.
  So a figure does all that people do from the first day, and both engines and all players see it do
  the same.
- `ModelData` gets skins, and each primitive its bones, which the model port fills in.

## Consequences

- A new pose needs nothing for figures: it is made once.
- A figure's hands close round nothing, and its hair and skirt do not swing.
- The thin renderer draws no boned meshes. The world viewer has nobody in it.
