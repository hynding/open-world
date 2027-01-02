# 0268: Crowns of sprays, and shade lit by sunny ground

Date: 2026-12-28. Status: accepted.

## Context

Trees near the player had crowns of lumpy balls with a picture of leaves stretched over their
flat sides, and hard edges against the sky. Shade in the middle of a clear day was nearly black:
the only light in it was the sky's, while in a town sunlit ground and walls send as much again
into it.

## Decision

- The picture of leaves has four sprays: bunches of leaves with nothing round them. A crown is
  six simpler clumps, each with four square sprays that stand out from it and lean their own
  way. The picture is 512 pixels wide where it was 256. A tree has fewer than 160 corners, as
  before.
- 15 percent of the sunlight on level ground is added to the light from all around. It fades out
  as the sun gets low, when houses shade the ground between them, and it goes when a cloud hides
  the sun. No light is followed from wall to wall.
- Runways have their number behind the bars at each end. It is the tenth of what a compass says
  to one who lands there. How far a compass points from true north is a constant for southern
  California; a region elsewhere needs its own.

## Consequences

- Shade shows its colours on both renderers without a new kind of light.
- A crown seen from very near shows its sprays as flat squares of leaves.
