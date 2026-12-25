# 0051: Main roads have lanes, and junctions are painted

Date: 2026-12-25. Status: accepted.

## Context

Every road had one lane for each way, however wide, so a car on a boulevard
stayed behind whatever was slow in front of it. Where cars stopped for a
junction and where people crossed was decided (ADR 0035, 0042) but could not
be seen.

## Decision

- A main road has as many lanes for each way as fit at three metres each.
  `Road::lanes_each_way` says how many, for whoever drives and whoever
  paints. A road has as many cars as before, shared between its lanes.
- A driver kept well below their speed for a second and a half moves over
  into the lane beside theirs, if it is clear ahead and behind for as long
  as they would close on anyone in it, and not near a junction.
- Only the lane by the middle turns left and only the one by the edge turns
  right, unless the road leads nowhere else. Two lanes that go on into one
  are taken in turn, the nearer car first.
- `streets_mesh` is told which ends of roads cars stop at, and paints a line
  there, with bars to cross on where there are lights. The runtime works
  that out from the same tile as the traffic does.

## Consequences

- Nobody drives into the oncoming lane to pass someone who moves. That is
  still done only for what stands in the way.
- Nobody moves over only to be in the right lane for a turn: a driver takes a
  turn their lane allows.
- The map's own count of lanes is not in the tiles, nor are one-way streets.
