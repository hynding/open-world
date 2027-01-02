# 0291: Footpaths lean with the ground

Date: 2026-12-28. Status: accepted.

## Context

The ground is graded for roads, so a road is level from side to side. It is not for footpaths,
which would cut a terrace twelve metres wide into every hill they cross. A path was drawn level
all the same, so on a slope half of it lay under the ground.

## Decision

- `Road::leans` says for each point of a line how much its surface rises to its left. It is empty
  for whatever is level, and takes one byte for each point of the others. It is part of format 15
  of the built tiles (0290).
- Whatever is laid along a road (`paint.rs`) follows it.
- The builder of the tiles measures it, and puts points between the others where a footpath would
  leave the ground by more than 5 cm.

## Consequences

- The built tiles of Santa Monica are 2 % larger.
- People still walk on the ground and not on the path, as before.
- Footpaths on bridges and piers are level.
