# 1010: Caves and leaning rocks are part of the terrain tile

Date: 2026-12-31. Status: accepted.

## Context

The terrain is one height at each place. It cannot show a cave, an arch or a rock that is
wider than its foot (features TER-03 and TER-04). Tunnels already lie in the terrain tile as
rows of sections (decision 0232), but have level roadways, straight walls and lamps.

## Decision

- A terrain tile holds the caves (`Cave`) and the leaning rocks (`Crag`) that lie wholly in it.
  - A cave is a row of sections: the middle of its floor, its half width, the height of its
    floor and of its arch, and how thick the rock over it is where the ground does not cover it.
    It ends in rock, or is open at both ends as an arch is. It has a floor of its own, or none
    where the floor of the sea goes on in it.
  - A crag is a middle, a base, a reach along and across, a height, the height of its edge, and
    how large its foot is and how far it is moved to one side.
- The rough surface is worked out from a seed when the mesh is built, the same everywhere. So a
  cave takes a few hundred bytes. Rock never stands further into a cave than its smooth arch.
- The ground is taken out where it runs through the room inside. That is worked out from the
  heights of each tile when its mesh is built, since coarser tiles lie at other heights.
- The rock is drawn and collided with from one mesh, on servers too. Whoever asks for the ground
  with their own height gets the floor of the cave, as in a tunnel (`height_under_m`).
- The opacity of a colour of the rock is how much of the light of day comes there: 1 outside,
  and 0.12 from 14 m on inside. A renderer that gives rock a pattern multiplies by it.
- In a cave there is a long echo, as there is a short one in a room.
- Terrain tiles have format version 5. A tile without caves and crags is written as before.

## Consequences

- No message or save changes: everyone reads the same tiles, so they see and touch the same rock.
- A cave stays within one tile of the finest level, about 600 m wide.
- A cave does not fork, and the light in it is baked: a lamp in it lights it, but the sun does
  not reach further in at sunset.
- A place still has one ceiling: two caves cannot lie one over another.
