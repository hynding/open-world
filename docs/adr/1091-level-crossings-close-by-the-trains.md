# 1091: Level crossings close by where the trains are

Date: 2026-12-31. Status: accepted.

## Context

Roads cross the railway on the level. Traffic must wait there, and players must see why.

## Decision

- A crossing is wherever a road for cars meets a track within 2 m of its height. It closes when a
  train will be there within `railway.crossings_close_s`, and opens when the last has left.
- Traffic sees it closed in every lane, at the gate and on the track itself.
- A gate is a thing that stands in the tile (`FittingKind::CrossingGate`). Its post and arm are
  figures the server moves, so every player sees the same, and its lights are the colour of the
  post, so that no message is needed for them. A crossing without a gate in the tile has none.
- Drivers' trains and the others sound the horn alike. A train that nobody drives brakes for
  whoever is on the track, but takes hundreds of metres to stop.

## Consequences

- The arms do not stop a player's car. A train that meets it does.
- A train that waits at a station near a crossing can keep it closed.
