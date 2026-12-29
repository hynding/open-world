# 0473: The ground is drawn as a satellite picture, a street map or a terrain map

Status: accepted
Date: 2026-12-29

## Context

A satellite picture is hard to read a street plan or the shape of hills from.

## Decision

- B goes through three styles while nobody plays. Street has pale land that streets and names stand
  out from. Terrain colours heights and depths, shades slopes and draws contour lines.
- Both are painted from the heights of the terrain tiles, beside the frame, eight tiles at once and
  those that are seen first. No more is downloaded.
- On these maps the surface of the sea is not drawn, for the ground has the colour of its depth.
  In satellite view tiles coarser than level 4 have none either: their cells are so wide that the
  sea floor rose through the middle of them.
- In play the ground is always the satellite picture.

## Consequences

- Repainting is what the seasons already did (one tile at once); a change of style has to be quick,
  so it may have more.
