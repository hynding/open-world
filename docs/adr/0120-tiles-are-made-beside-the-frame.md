# 0120: Tiles are made beside the frame and the tick

Date: 2026-12-25. Status: accepted.

## Context

A tile was decoded, meshed and handed to the renderer in the frame it arrived
in, and the server did the same with the ground players stand on. Measured on
a cloud machine with no graphics card, over a scripted drive of a minute, the
longest frame of the client's half took 100 ms at Low and 256 ms at High, and
the longest tick of the server's half 110 ms. Nearly all of both was tiles.
Three quarters of the server's share was the physics engine sorting the
triangles of a new mesh.

## Decision

- A tile is built in two steps. Making it touches nothing but its bytes and
  runs as a job on the task port. Placing it hands what was made to the
  renderer or the physics engine.
- The physics port gives a `shape_maker`: a function that can be sent to any
  thread and works a shape out ahead. What comes back is `Shape::Ready`,
  whose inside is the adapter's own. An adapter that gains nothing by it
  gives the shape back as it was.
- What others need of a built tile as soon as it is there (posts, room to
  park) is worked out with it.
- The client places as many tiles a frame as its tier allows. The server
  places one of each layer a tick, since cars and people settle on each.
- Damage may change while a tile is being made. Placing it looks at what is
  damaged by then and makes again only what differs.
- The near-by look of a tile's buildings and trees (0093) is a job as well,
  one tile at a time. A look made before something in the tile was damaged is
  thrown away.
- A page in a browser has one thread. Its task port says that it runs one job
  at a time beside the frame, and keeps the jobs in a queue it goes through
  between frames. A job cannot be cut short, so what makes a tile is written
  as steps (read it, its lights, its street things, its buildings in four
  parts, its streets, its fences, its trees), and where only one job runs at a time each step is a
  job of its own. With threads to spare the steps run as one job.
- Where the task port runs jobs inline, the client makes no more in a frame
  than 16 KB of built tiles, and the server one tile of each layer a tick.
- A run that must come out the same (lockstep, recordings, replays) makes
  every tile in the tick it arrives in, whatever the task port can do.

## Consequences

- In the same drive the longest frame spends 13 ms on tiles, and the longest
  tick is 20 ms.
- A tile is drawn a frame or two later than it was.
- The renderer still uploads meshes on its own time; that is the adapter's
  affair.
- Shapes worked out ahead cannot be swept through the world.
