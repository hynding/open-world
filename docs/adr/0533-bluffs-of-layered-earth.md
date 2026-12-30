# 0533: Steep ground is layered rock and earth

Date: 2026-12-29. Status: accepted.

## Context

The bluffs of the Palisades were the picture from above, one pixel for each 10 m, drawn out
down a slope: a smear with the grain of a lawn on it. The plan asks for separate rock meshes
where heights cannot give the shape of a cliff.

## Decision

- A `Grain` may have `Bluffs`: the way up, how high the mesh lies, and how steep the ground
  is where bare rock begins to show and where nothing else does. The terrain's is from 32 to
  41 degrees.
- The renderer draws layers of sand, silt and gravel there, which keep their height from one
  tile to the next, with gullies down through them that catch the light. Where the picture
  is green the slope stays green a while longer.

## Consequences

- The shape of the ground stays as it is, and so does what one stands on. Overhangs and
  caves need meshes of their own and are not made.
- The colours are those of the bluffs of Santa Monica and the Pacific Palisades. Rock of
  another kind elsewhere would need a colour from the map.
- Renderers that cannot do it draw the ground as before; the thin renderer does.
