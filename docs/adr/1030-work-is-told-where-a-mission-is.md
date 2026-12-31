# 1030: Work is told where a mission is, and shown on the small map

Date: 2026-12-31. Status: accepted.

## Context

Whoever took orders round or drove people for money was told the way only in the line over the
bars. Every offer of a key ("Press E to ride") took its place, so the way was gone as soon as they
stood beside anything. Nothing on the small map showed where to go, not for a mission either: the
column that stands at the place is seen only when one faces it. North was a red tick that new
players took for a target.

## Decision

- Work that a player has taken on (`WorkTold`) has a title and a line at the top left, where a
  mission has them, and a marker at its place. A mission, its ending and a timed challenge come
  first. While they do, the way is told in the line over the bars as before.
- Markers are also drawn on the small map, as an orange ring that stays at the rim when the place
  is farther off. North is a letter.
- A step that a `way ... wait` ends tells how long there is ("3:52 left").
- Choosing a job on the phone puts the phone away and says where to look.

## Consequences

Status messages keep their form, so the version of play messages does not change. Whoever has
nothing else to do sees "Drive about until somebody wants a ride" while on shift.
