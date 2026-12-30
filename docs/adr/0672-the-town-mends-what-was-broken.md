# 0672: The town mends what was broken, and records follow their thing

Status: accepted. Builds on 0015 and 0551.
Date: 2026-12-30

## Context

Fallen buildings are built again after some days. Broken trees, lamps, fences, windows and
holes in walls never were, so on a server that is never emptied a street would only ever get
worse. A record of damage names a thing by its number in a tile's list. When the tiles are
made anew, as every change of the pipeline does, the same number may be another tree.

## Decision

- Beside the record the server keeps when something was last done to each thing, and where
  that thing stands. Both are in the save (`KeptMark`).
- After some days of the world's clock with nobody within 200 m, a thing is as built again:
  street furniture after 2, windows and walls after 4, trees after 30. The rule set `mending`
  has the numbers, and `mending.enabled=0` leaves things broken for good.
- When the tiles of a save's records have come, each record goes to what stands where its thing
  stood, within 0.75 m, or 3 m for the middle of a building. If nothing does, it is let go.

## Consequences

- Saves from before have no places. Their records are taken as they are, once, and have a
  place from then on.
- The days are those of the world. With its clock at the usual pace they are real days, so a
  player alone will seldom see it happen, and a server's town keeps up with its players.
