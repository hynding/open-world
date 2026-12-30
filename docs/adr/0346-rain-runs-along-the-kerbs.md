# 0346. Rain runs along the kerbs

Date: 2026-12-30. Status: accepted.

## Context

Wet streets darkened and had puddles, but no water ran off them, though they have
gutters and drains. The feature catalogue names runoff (TER-14).

## Decision

- Water runs down each gutter from the highest place, or the last drain, to the next
  drain. It gets wider on the way, and wider the harder it rains.
- Its shape is worked out from the roads near the eye alone (`ow_built::runoff_mesh`), when
  the eye has gone 9 m or the amount has changed, and not with the tile: a tile's worth
  would take about a megabyte that is hardly ever seen.
- It moves by the ripples a material can have, whose way is down the gutter, so nothing is
  sent to the renderer while it runs.
- It comes within a minute of the rain and is gone some minutes after it. It is only looks:
  grip goes by the wetness of the ground as before.

## Consequences

- Private roads and car parks, which have no gutters, have none.
- It stops at the mouth of another street and does not cross it.
