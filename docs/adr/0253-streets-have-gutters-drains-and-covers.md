# 0253: Streets have gutters, drains and covers

Date: 2026-12-27. Status: accepted.

## Context

A street was even asphalt between its painted lines from kerb to kerb. From where a walker
or a driver sees it, that reads as a plan and not as a street. The map has nothing of what
lies in the surface.

## Decision

- Main roads, side streets and residential streets have a concrete gutter 38 centimetres
  wide along each kerb.
- Drains are cut in the kerbs on both sides every 70 to 120 metres, iron covers lie in the
  lanes every 35 to 90, and filled trenches of darker asphalt every 30 to 110.
- They are part of the street mesh, which a client makes from a built tile, and come from a
  number of the road's own, so the same street always has the same ones. Nothing is sent
  and no tile is built again.
- They keep 2 metres from other roads, and lie lower than paint.

## Consequences

- They are looks alone: rain does not run off by them, and no wheel feels a cover.
