# 0960: A front door opens without holding up the frame

Date: 2026-12-31. Status: accepted.

## Context

What there is to run into in a tile of the town is one mesh, and so are its buildings as they
are drawn. When a front door opens, both are made anew. On a desktop a thread does that. A page in a
browser has one thread, where every visit to a home and every broken door stopped the game for
180 ms on a quiet machine: 60 to 75 ms for the physics adapter, 50 to 65 to draw, and the
frame itself.

## Decision

- What there is to run into in a tile whose doors changed is cut into pieces of at most 3,000
  triangles, one body with several colliders. Making each ready is a step of a job, so that a
  page does other things in between. A tile that comes for the first time is still one mesh.
- The buildings of a tile are drawn anew in steps too, where only front doors, and what goes with
  them, have changed. The tile keeps its old look until then.
- A wall or a window that breaks is still drawn in the same frame: a blow has to be seen to land,
  and a door has time, as nobody walks in before the server has worked the walls over.
- Where the task port runs jobs at once, all is done at once as before, and runs are repeated
  the same.

## Consequences

- A door is seen open a few frames later than the server says so.
- Two triangles of one wall may lie in different pieces. Physics adapters smooth over seams within
  a mesh only, so something that slides along such a wall could catch on one in rare cases.
