# 0157: Aircraft burn fuel, and what a player rides is kept

Date: 2026-12-25. Status: accepted. Builds on 0155 and 0156.

## Decision

- **Aeroplanes and helicopters burn fuel by the power they use**, from tanks
  of 100 and 180 litres (`fuel.plane_tank_l`, `fuel.helicopter_tank_l`).
- **Dry, neither falls.** An aeroplane loses its engine and glides. A
  helicopter comes down at the pace of a gentle landing, still steered, and
  stays down until it is filled.
- **Whoever sits on or in something that burns fuel fills it up from there**,
  with the number the line at the bottom of the screen names: motorcycles and
  aeroplanes at a filling station, aircraft within 10 m of a helipad
  (`fuel.pad_reach_m`). The use control still gets off.
- **A saved game keeps motorcycles, boats and aircraft** as it keeps cars:
  those within 60 m, those by houses that are owned, and those nobody has come
  near yet, up to 32, each with what is in its tank. One that is kept near the
  start takes the place of the one a session would have put out there.

Saved games go to version 8. Older ones still load.

## Consequences

- Boats are filled only from cans: no quay in the map is known to sell fuel.
- Submersibles have no gauge. Nor does traffic, which never stops for fuel.
- An aircraft that is in the air when the game is saved is found on the ground
  under it. One that was over the sea is lost, unless it floats.
- A helicopter that waits on a helipad is the pad's and is not kept.
