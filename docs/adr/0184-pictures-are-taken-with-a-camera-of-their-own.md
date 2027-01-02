# 0184: Pictures are taken with a camera of their own

Date: 2026-12-26. Status: accepted.

## Context

The plan has a photo mode (UIX-05): the world stops, a free camera goes about
with its own lens, and the hour can be changed. A client could fly a camera or
play, but not both, and only the automated checks could save a frame.

## Decision

- P turns photo mode on and off, or Select on a gamepad and "Photo" on a touch
  screen. The camera starts at the view the player had and stays within 60 m of
  them, so it is no way to scout ahead when playing with others.
- The world waits only where one process keeps it for one player:
  `Simulation::advance` runs no ticks while the client says it is taking pictures.
  On a server the player stands with nothing pressed, and the screen says that the
  world goes on. No message to the server changes.
- The lens, the light let in, the lean and the hour of the sky belong to the
  client's camera and sky. Lamps, windows and shadows follow the sky, so a street
  can be seen at dusk while it waits at noon.
- Devices need no controls of their own: buttons still press keys (0182), and in
  photo mode they press the ones a camera has.
- `RenderPort::take_picture` keeps the next frame drawn. The core gives a name
  made of the place and the hour; the adapter chooses the folder or the download,
  never writes over another picture, and says where it goes. An adapter that
  cannot returns `Unsupported`, and the player is told.
- The interface is put away for the few frames around a picture, except for the
  credits, which the licence of the map data asks for.

## Consequences

- Renderers have one more call to make, and `ow-conformance` checks it.
- Showing another hour does not move people, tides or shop hours: only the light.
- There is no blur for depth, no filter and no posing, and a replay cannot yet be
  flown through with this camera.
