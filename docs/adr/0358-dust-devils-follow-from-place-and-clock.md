# 0358. Dust devils follow from the place and the clock

Date: 2026-12-31. Status: accepted.

## Context

Hot still days had shimmer over the ground and nothing that moved.

## Decision

- `ow_weather::whirl_in` says whether a square of land of some 190 metres has a dust devil at a
  moment: the more the air wavers (`Weather::wavers`), the more turns of 100 seconds have one. It is
  worked out from the square and the clock, so all players see the same and nothing is sent.
- The client draws those within 420 metres that stand on sand, dry earth or a street, as puffs that
  wind up and lean behind the wind.

## Consequences

- They push nobody and carry nothing off.
