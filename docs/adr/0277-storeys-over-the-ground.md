# 0277: Storeys are counted from over the ground

Date: 2026-12-28. Status: accepted.

## Context

The walls of a building start under its lowest corner. Storeys were counted from there, so on a
slope the ground cut through rows of windows, and most houses in the hills had some half buried.

## Decision

- Built tiles say from format version 10 how high the ground is at each corner of a building that
  stands on a slope, in steps of 0.1 m above its base: one byte a corner. A building with level
  ground, where no window is touched, says nothing.
- The storeys of such a building are counted from its highest ground, as houses are built, and go
  on below it where the slope leaves room for more.
- A window that would be in the ground is left out, bay by bay, and the wall there has the same
  boards, bricks or panels. The picture of walls has one more row for them.
- Bands and balconies are at the same storeys. A building with a shop in it counts from the foot
  of its walls as before, for its shop's front does.

## Consequences

- Built tiles must be made again and are 7% larger. Older ones read as before.
- The roofs of 0276 and this make the buildings of a street 13% more to draw.
