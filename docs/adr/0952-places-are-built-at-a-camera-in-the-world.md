# 0952: Places are built in the world, at a camera

Date: 2026-12-31. Status: accepted.

## Context

There were three ways to build a place in the game: on a map from above, on foot at arm's
length, or at a camera that goes where it likes. The first hides heights, and the second
makes a roof hard to reach.

## Decision

- Whoever builds is at a camera of their own, up to 200 m from where they stand. The world
  goes on. They walk about in the place whenever they like, and go back to building.
- What is held is seen through where it would go: on the ground, on a roof or a deck of the
  map, on top of a thing or beside it. By default it stands in line with the first thing of
  the place, on a grid of half a metre.
- Everything is one press on a mouse, keyboard, gamepad and touch screen. Lists have at most
  nine lines, for the digits.
- A place is kept as it is built, with the player's own files, after every change. There is
  nothing to save.
- `play/building` decides what is asked and keeps it, and holds no picture and no port but
  storage. `earth/builder_layer` has the camera and draws. In a world of the player's own
  the places they want are put up by the same asks whenever they play.

## Consequences

- To change a place its ground has to be near, within 400 m, as nothing else is known there.
- What the map has cannot be taken away or moved.
