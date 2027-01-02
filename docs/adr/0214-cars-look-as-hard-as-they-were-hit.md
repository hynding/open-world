# 0214: Cars look as hard as they were hit

Date: 2026-12-26. Status: accepted.

## Context

A car lost strength in a crash, limped and at last stood still, and its driver was told
so in words. It was drawn as new all the while, so nobody else could tell.

## Decision

- A figure says how knocked in its front, back, left and right are, each from 0 for
  whole to 3 for crushed, in one byte. Play messages still have version 47, which no
  one has been sent yet.
- The server adds up what blows on each side took and works the dents out from that and
  from the strength the car has left, so that mending takes them out again little by
  little. Traffic is dented the same way.
- Saves and handovers do not carry which side was hit: a car that comes back damaged is
  dented at the front.
- The drawing pushes the metal of the car in by up to half a metre, crumples it, scrapes
  its paint, cracks the panes of a side that was hit hard and puts its lamps out. An
  engine under a crushed front steams.
- What a car collides with stays the whole car.

## Consequences

- Each different set of dents of each colour of car is a mesh of its own, made when it
  is first seen.
- Doors, bonnets and wheels do not come off (they do since ADR 0440), and headlights of a
  dented car still light the road at night if its engine runs.
