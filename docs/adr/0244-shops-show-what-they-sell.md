# 0244: Shops show what they sell

Date: 2026-12-27. Status: accepted.

## Context

The windows of a shop were two dark panes, the same for a bakery and a surf shop, and the
band over the ground floor of its building ran across its door.

## Decision

- `ow_built::add_displays` puts goods in the windows, in a frame 24 cm deep that comes out of
  the wall. What they are follows from the kind of place, which the caller says; which and
  where follows from the place's seed. They are drawn from near only and are not solid.
- A window that is broken shows nothing but its hole.
- A wall with the front of a shop in it has no band.

## Consequences

- A shop takes up to 1,800 triangles more while its tile is near, and none after.
- There is no pane before the goods: nothing here draws clear glass.
