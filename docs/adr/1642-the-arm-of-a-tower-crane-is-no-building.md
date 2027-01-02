# 1642: The arm of a tower crane is no building

Date: 2027-01-01. Status: accepted.

## Context

A crane over a building site was two boxes among the buildings of its tile: a mast and an arm. An arm
that is part of a tile's mesh cannot turn.

## Decision

- **`begin_sites` gives the arm as a `SiteCrane`**, worked out when a tile is read and not kept in
  its file. The mast stays a building.
- **Near the players the server has each crane as a machine**, put up within 260 m and taken down
  beyond 340 m. Farther off every client draws the arm from the tile (`earth/cranes.rs`) and hides
  it where the server has one.
- A crane is worked from the foot of its mast, with the camera at the hook.
- **Loads lie on the highest floor** of such a site, so that there is something to lift.
- The hook stays over what is below it: the line is wound up where a floor comes under it.

## Consequences

- Built tiles are as they were; they need not be made again.
- The numbers of the buildings of a tile with two sites have moved by one after the first.
