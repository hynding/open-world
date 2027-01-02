# 1101: Tiles that are changed are read again while the old ones stay

Date: 2026-12-31. Status: accepted.

## Context

A place changes while people stand in it. What is built on a tile is worked out in one go: its
meshes, its solid, its doors, shops and lights. Changing one thing in all of those by hand would
be a second way to make a tile, and there would be mistakes in it.

## Decision

- When the changes of the map are others, server and client each look which tiles would come out
  otherwise. Only those are read again and made anew, by the same steps as any tile and in the
  background like it.
- The old one stays, to be seen and to be stood on, until the new one takes its place in the
  same tick or frame. The client makes one at a time, those that are seen first.
- If one cannot be read, the old one stays and it is tried again.
- On the server whoever keeps something about a tile is told which were made anew: records of
  damage go with the thing they belong to, by where it is, and those of things that are gone
  are dropped.
- A client draws what is put down itself until its tile has it, so nothing vanishes in between.

## Consequences

- Taking away one tree makes a tile of up to 900 houses anew. That is seconds of work on a slow
  machine, but not in a frame.
- A recording holds the places as they change, and playing it back reads the tiles again in the
  same ticks.
