# 0349. Fire engines and ambulances stand before their stations

Date: 2026-12-31. Status: accepted. Follows 0852.

## Context

Ambulances and fire engines set out from the lane beside their station, out of sight of
everybody. The stations themselves were buildings like any other: nothing showed whose
they are, and whoever stood before one saw nobody leave.

## Decision

- **A fire engine and an ambulance stand before each fire station** that a player comes
  within 280 m of, with their front to the road, where walls, trees, other cars and slopes
  leave room. A station without room has none.
- **The one that is needed drives out from there**, by the same curve that cars take round a
  corner, and may be watched doing so. It is the same entity and the same body, now driven
  by the traffic.
- **It is back** once every player is out of sight of the station, 130 m, and taken away when
  all have gone 380 m.
- `emergency.stands` set to 0 leaves them out.

## Consequences

- No message changes: they are drawn as the ones in traffic are.
- A station more than `emergency.from_station_m` from the call by road still sends help that
  comes into view on its side, and the one that stands there stays.

## Left out

Driving back into the station, doors that open, and crews on foot before it.
