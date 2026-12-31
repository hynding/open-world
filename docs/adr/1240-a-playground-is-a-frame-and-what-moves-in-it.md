# 1240: A playground is a frame and what moves in it

Date: 2026-12-31. Status: accepted.

## Context

The map has playgrounds, and their swings, slides, seesaws, domes and bars were part of the mesh of
the tile: solid, still, and of no use to anybody. The plan (LIF-04) wants people to play there. It
leaves children as individuals out of the first release.

## Decision

- **`ow_built::playthings` says where each thing of a playground stands**, worked out from the tile
  as its mesh is. The server and the clients read the same tile, so no new data is sent and the
  tiles stay as they are.
- **What stands still stays in the mesh; the seats of swings and the planks of seesaws are things
  of the world.** The server sets them up within 120 m of a player, moves them, and takes them
  away beyond 150 m.
- **How they move is in `ow-games`** (`SeatSwing`, `SeesawPlank`, `SlideRun`): a pendulum whose
  rider kicks in time, a beam with a weight at each end, a slope with some rub. They know nothing
  of the world.
- **A player sits down with the use key.** Forward swings higher, backward slows, jump leaps off
  with the speed the seat has, and a fall from there hurts as any other does. A slide is reached
  by its own steps. A seesaw takes two: a friend, or somebody of the town who waits by it.
- **Online, whoever is on a swing or a seesaw is drawn as late as it is**, not ahead of everything
  as a player's own body is otherwise. They would be drawn beside their seat.
- **People of the town play too, and all of them are grown-ups.** By day, when it does not rain,
  one may be on a swing, go round on a slide, or wait by a seesaw. Who and when follows from the
  place and the day. Nobody stays on after hours unless a player is beside them.

## Consequences

- A viewer without a server shows swings without seats and seesaws without planks.
- The climbing dome and the bars stay solid things that nobody of the town uses.
- Rules `playground.*` set how all of it goes; `playground.enabled = 0` has it all stand still.

## Left out

Children, merry-go-rounds, spring riders and sandboxes, chains that go slack, and things that are
broken off by a car.
