# 0232: A tunnel is part of the terrain tile

Date: 2026-12-27. Status: accepted.

## Context

The coast highway joins the freeway through the McClure Tunnel. The terrain is one height
at each place, so a road under the ground could not be drawn, driven or stood on, and the
road was left out of the map. Pools and ponds already are openings in the terrain with a
floor and sides of their own.

## Decision

- A terrain tile holds the tunnels (`Bore`) that reach into it, whole, as it holds pools.
  Each is a row of sections: the two feet of its walls, the height of the roadway, the
  height of the ground beside, and whether it is open above from there on.
- Where it has a ceiling the ground over it stays as it is. Where it is open above, a
  cutting is taken out of the ground.
- Its bed, walls, ceiling, portals and lamps are built from the sections with the pools'
  mesh, which is drawn and collided with already.
- There can be two heights at one place now. Whoever asks for the ground says how high
  they are (`height_under_m`, `floor_m`, `ground_under_m`), and gets the roadway if that
  is under the ceiling. The plain height of a place stays that of the top.
- Terrain tiles have format version 4. A tile without a tunnel is written as before, so
  older tiles are read and are not built again.

## Consequences

- The built layer holds the road alone, as for any street, and needs no new format.
- What asks for the plain height of the ground at a place in a tunnel gets the hill's.
  Traffic, players, vehicles and the camera ask with their own height.
- A cave can use the same sections later, if it has a level floor.
