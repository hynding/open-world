# 1895: What is on a tile's walls is made in three steps

Date: 2027-01-02. Status: accepted.

## Context

A tile near the player gets balconies, trims, billboards, murals, doors and garages on its buildings.
All of it was one step of the tile's job. A page has one thread, so the step was one long frame: 17 to
18 ms in Chromium on a full tile. A tenth of it went into murals: for each building that could have one,
the streets of the tile and the outline of every other building were worked out anew, twice.

## Decision

- `add_entrances_part` adds the same in three parts, and the job takes a step for each.
  `add_entrances` adds them all and gives the same mesh as before.
- `Murals` holds the streets and outlines of a tile while its buildings are gone through. A building
  whose box does not hold a place is passed over without looking at its corners.

## Consequences

- The longest step on the 60 fullest tiles of a town takes 8 ms instead of 21 on the same
  machine, and the meshes are the same to the bit.
- A tile near the player is ready two steps later.
- A new thing on walls goes in the shortest part, and a part that grows past a few ms is divided.
