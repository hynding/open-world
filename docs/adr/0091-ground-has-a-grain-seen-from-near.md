# 0091: Ground has a grain that is seen from near

Date: 2026-12-25. Status: accepted.

## Context

The picture on the ground has one pixel for each 10 metres. Someone who stands
on it sees one flat colour, and streets are one flat grey.

## Decision

- A material may have a `Grain`: how many metres its texture coordinates span,
  how deep the pattern is, and where it fades. The renderer makes the pattern:
  blades and tufts of grass where the base colour is greener than red, clods
  and grains of soil elsewhere, each left out where a pixel covers more than
  one of them. No picture of it is stored or sent.
- Terrain tiles from level 14 on have it, faded out between 40 and 140 metres,
  and streets have a faint one.
- A renderer that cannot do it leaves the surface plain. The null renderer and
  the conformance checks refuse a grain whose numbers cannot be.

## Consequences

- The Bevy adapter has one more shader. The thin renderer draws no grain.
- The grain is colour only: it does not catch the light, and grass has no
  height.
