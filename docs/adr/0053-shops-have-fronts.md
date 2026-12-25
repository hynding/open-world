# 0053: Shops have fronts

Date: 2026-12-25. Status: accepted.

## Context

A shop was a doorway in a plain wall with its name over it. In a wall of
windows (ADR 0049) a door in between is easily missed, and at night there was
nothing to say that anyone was in.

## Decision

- Each place in a tile has a wide window on each side of its door, where the
  wall has room, and an awning over all of it in one of six colours chosen by
  the place's own number.
- Plain wall covers the windows the wall would have had there.
- The glass is cut from one pane of the picture of windows, which is always
  clear and always lit, so a shop front needs no material or draw of its own
  and goes dark with the street in a power cut.
- Two shops in one wall share the room between their doors.
- When a wall is knocked in, the shop windows in that wall go with it.

## Consequences

- About 20 triangles for a shop, in the mesh of the buildings.
- The windows are lit all night, whether the shop is open or not, and nothing
  can be seen through them.
- An awning is not solid.
