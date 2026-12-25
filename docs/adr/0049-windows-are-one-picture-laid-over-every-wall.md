# 0049: Windows are one picture laid over every wall

Date: 2026-12-25. Status: accepted.

## Context

The map gives a building an outline, a height and a colour, and nothing of
its windows. Plain walls made a street of any height look like a model in
card, by night most of all. Windows as geometry would multiply the
triangles of a city by some hundreds.

## Decision

- `ow-built` draws one small picture of eight bays by eight storeys, the same
  on every machine, that is multiplied into a wall's own colour. A second one
  says which panes give off light at night.
- The mesh of a tile's buildings carries texture coordinates that fit a whole
  number of bays and storeys to each wall, and start somewhere else in the
  picture for each building. Roofs, rooms and small walls point at a spot of
  bare wall, so one material still draws everything in one go.
- `MaterialDesc` gains `emissive_texture`, a picture multiplied into the
  light a surface gives off.
- Each tile's buildings are placed twice from one mesh, dark and lit. The lit
  one is shown while the street lights are on, so windows go dark with them
  in a power cut.

## Consequences

- A vertex of a wall costs 8 bytes more, and nothing else is added for each
  building.
- The windows are not real. A window may be cut by a door or a hole, and the
  foot of a wall on a slope may hide part of the lowest row.
- Every building has the same kind of window. Glass towers and shop fronts
  would be further pictures.
