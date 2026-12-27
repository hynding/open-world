# 0256: Pavements are laid of slabs

Date: 2026-12-27. Status: accepted.

## Context

Pavements were one plain grey strip. Joints of their own triangles would be tens of thousands
to a tile, and lines a centimetre wide flicker when they are far off.

## Decision

- The texture coordinates of a pavement say how far along and across it a place is, over
  `PAVED_FROM_U`. Those of the rest of a street stay metres on the plan.
- `Grain::slabs` is new in the render port: where slabs lie and how long each is. The renderer
  that draws grain draws a dark joint at the end of each, less where a pixel covers more than
  the joint, and gives each slab a tone of its own.

## Consequences

- No tile changes, and no triangles are added. A renderer without grain draws no joints.
- Slabs are counted from the start of a road, so joints do not meet across a junction.
