# 0289: The brush covers the hills

Date: 2026-12-28. Status: accepted.

## Context

The hills above the Palisades looked nearly black with a few small shrubs on them. The picture
of the land from above is dark where brush grows, for most of what it shows is shade between
leaves. That colour was laid on the bare ground, and the plants that shade it were then drawn
on top, far fewer and smaller than there are.

## Decision

- `ow_ecology::color_ground` takes the shade out of dark ground in leaf: its brightness goes
  half the way to a fixed one, and its colour part of the way to old leaves and earth. Water,
  streets, roofs and light ground stay as they are.
- In scrub and chaparral a shrub is a clump, 1.8 times as broad as one plant, and more of the
  places for tall shrubs carry one. Far off, where the low shrubs are left out, the tall ones
  are broader by the share that is missing.
- The middle detail reaches 300 m rather than 240 m.

## Consequences

- A view over the canyon has about 40 % more plants and 30 % more triangles than before.
- Only the inner 45 % of a clump slows somebody on foot, so walking there is little harder than
  before. There is more brush to burn.
- Woods seen from far off, past the reach of plants, are lighter as well.
