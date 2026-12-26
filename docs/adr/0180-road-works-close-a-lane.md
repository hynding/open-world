# 0180: Road works close a lane

Date: 2026-12-26. Status: accepted.

## Context

The plan has works and closures: cones, barriers, diversions and resurfacing.
The map says nothing of where works are, and they change by the week.

## Decision

- Works are put on main roads that have a lane to spare each way, so that no
  road is ever shut. Each such road has works in 6 of 100 weeks, chosen by its
  number and the week, so that every player and every server sees the same.
- The lane by the edge is closed for 36 metres: a slanting row of cones, a
  barrier with lamps, cones along the lane, new asphalt and gravel behind them,
  and a sign 22 metres before. They keep off junctions and bus stops.
- Drivers treat the closed lane as something left standing in it, which has them
  move over as they do behind anything slow. They slow down beside works, and no
  car appears inside.
- A crew of three is there on weekdays from seven to four.
- Cones, barriers and signs are loose things like crates: they can be kicked,
  lifted, thrown and driven into. What a player has carried off stays with them
  when the works are cleared.
- Works appear only where nobody would see it happen.
- `ow_traffic::WorksRules` holds the numbers, under `works`.

## Consequences

- There are no diversions: a road with one lane each way never has works.
- The crew stands at its posts and cannot be talked to, as the keeper of a
  market stall. Its machines are not modelled.
- A crossing of the closed lane on foot is possible anywhere, and townspeople
  keep to the pavement as before.
- Three new figures take play messages to version 35.
