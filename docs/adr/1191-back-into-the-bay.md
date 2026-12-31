# 1191: Engines drive out of their bay and back into it in reverse

Date: 2026-12-31. Status: accepted.

## Context

Traffic follows lanes. An engine that was done drove off like anyone else and went out of being
where nobody looked, and its place before the station was filled again unseen. Between a bay and
the road there is no lane.

## Decision

- **Each bay has one way to the road**, worked out once when the station comes near: straight out
  through the doorway, then a curve onto a lane. Of all lanes, places along them, and widths of the
  curve, the shortest is taken that has room for the vehicle between the sides of the doorway,
  buildings, trees and posts. The near side of the road comes before the far side.
- **Out:** the driver waits for the door, drives when nothing is ahead, and joins the lane.
  Whoever stands in a bay is sent before anybody else, also to somebody only 12 m beyond where it
  comes onto the road (one that stands in the open, from 60 m on). One not wanted any more before it
  is out goes back in the way it came.
- **Back:** when a crew is done, its vehicle takes the shortest way to the end of that curve, without
  a siren and stopping at red lights. It stops there, others leave it room, the door goes up, and it
  goes back in along the same curve in reverse, beeping. Then it is again what stood there before.
- One that waits a minute for a clear way, or that no road leads home from, drives off as before.
  After `emergency.back_after_s` (120 s) another comes along the road from out of sight, so that no
  station a player watches stays empty, and nothing appears in it before their eyes.
- `emergency.returns` set to 0 has everybody drive off as before.
- A bay without any way out is not used: its vehicle stands before the station (0349).

## Consequences

- `traffic/bays.rs` holds it all. A vehicle in a yard is left out of what follows lanes, as those at a
  pump are (`is_off_the_lanes`): new rules for traffic ask that.
- No message, save, recording or tile format changes: what clients see is a vehicle that moves.

## Considered

Lanes laid through the station in the map tiles: every car would have to be kept off them. Driving
in forwards: an engine then has to back out into the road for a call, which is why real crews back
in.
