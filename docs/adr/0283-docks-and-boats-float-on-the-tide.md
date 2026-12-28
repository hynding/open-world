# 0283: Docks and moored boats float on the tide

Date: 2026-12-28. Status: accepted.

## Context

The map has a line for each of some 1,200 floating docks of Marina del Rey, and nothing
of them was drawn: the largest harbour for small boats in the region was empty water. The
sea goes up and down by up to 2.7 m there (0190), so a dock that stands where it is would be
under water at high tide and in the air at low.

## Decision

- Built tiles have two more kinds of area (format 12): `Dock`, a strip like a runway with
  the height of its deck at each corner, and `Berth`, four corners round the water a boat is
  kept on, its stern first. A height of up to 0.7 m is over the sea, and a greater one is
  where a gangway ends ashore.
- `ow_built::docks_mesh(tile, sea_m)` makes the docks and the boats for a level of the sea,
  and `docks_solid` the simpler shapes there are to stand on and run into. They are not in
  the meshes of the buildings.
- Which boat lies on a berth is drawn from its place: a bit more than half of those over
  6.5 m sail, the longest motorboats have a second deck, and the shortest boats are open.
- The client and the server each make them again when the tide has gone 3 cm up or down. In
  play as fast as life that is every few minutes; the shapes are small. A storm surge and a
  tsunami do not lift them, as they do not raise the level the tide is told as.
- `check_tide` has a player wait on a dock from the highest tide of 2022 to low water, where
  the physics adapter has triangle meshes.

## Consequences

- Tiles of format 11 are still read, and have no docks.
- The boats are scenery: nobody can sail them, and they do not roll.
