# 1251: The room in a tile's streets is looked for once

Status: accepted
Date: 2026-12-31

## Context

Street lights, benches and trees, tables before shops, street signs, speed signs, bins and parked
cars all keep clear of the roads, the trees and the houses of a tile. Each of them listed those anew:
nine times for the tile as it is drawn, and eight times for the tile as it is played. In a browser
one such list of a tile in the middle of town takes 44 ms, and nine of them fell in the same few
frames. Record 0430 had asked for what is found once to be passed on; this was still left.

## Decision

- `ow_built::StreetRoom` holds what is in the way along the streets of one tile, and where the lights
  of the map stand. Each is found the first time that somebody asks.
- `street_lights_in`, `fittings_in`, `street_tables_in`, `street_signs_in`, `speed_signs_in`,
  `kerb_bins_in` and `ParkingRoom::within` take one. The functions without it are as they were, for
  those who need a single thing.
- The work on a tile, for drawing and for playing, begins with a new one and drops it at the end.

## Consequences

- All of it stands where it stood.
- A `StreetRoom` is good for one tile that does not change. Take a new one after changing the tile.
- Somebody who adds a thing that stands in the street should take the room as well.
