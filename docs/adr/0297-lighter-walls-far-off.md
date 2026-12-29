# 0297: Walls far off keep the windows that are in the ground

Date: 2026-12-29. Status: accepted.

## Context

Windows that a slope would bury are left out of a wall, which cuts it into many pieces. That was
done in every tile. In tiles 1 to 3 km off it was over half of all the points of the buildings:
69 a building where its shape needs about 32. A browser tab on Wilshire Boulevard held 355 MB of
tiles and is allowed 288.

## Decision

- Only tiles of the finest level leave such windows out. In coarser ones a wall is as few pieces
  as its picture allows, and the ground covers what is in it. Sheds far off have plain walls.
- A place in one picture is counted as 4 bytes a vertex, since the renderer now packs it so.
  Streets, whose coordinates are metres, still count 8.

## Consequences

- The nine tiles of level 13 round Santa Monica take 17 MB instead of 37. The tab holds 269 MB.
- Other tiers have room for finer tiles within the same memory.
