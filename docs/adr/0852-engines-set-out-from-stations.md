# 0852: Ambulances and fire engines set out from their stations

Date: 2026-12-30. Status: accepted. Follows 0187 and 0712.

## Context

Every ambulance and fire engine appeared on the nearest lane out of sight. In a real
town they come from somewhere, and from the same direction each time.

## Decision

- **A world gives its stations** in `PlayConfig::stations`: fire stations, bases of
  rescue helicopters and moorings of rescue boats.
- **An ambulance or a fire engine starts at the fire station nearest to the call**, on
  the lane beside it, if that is 60 to 900 m away along the roads and nobody sees it
  appear.
- **From farther stations it starts on the side its station is on**, as near to it as
  help can be and still come within a minute or two. Whole ways of kilometres would
  leave somebody lying there too long.
- Players near by are told which station sent it.
- Helicopters and boats come from the direction of their base, for the same reason.
- **Police cars are sent as before.**

## Consequences

- With no stations given, everything is as it was.
- The limit is `emergency.from_station_m`.

## Left out

Engines that stand in their station and drive back to it, doors that open, and stations
that have nobody left to send.
