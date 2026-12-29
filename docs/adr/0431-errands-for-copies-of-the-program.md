# 0431: Errands can be run by another copy of the program

Status: accepted
Date: 2026-12-29

## Context

A page in a browser has one thread for everything (0120). Threads that share memory need a page
served with special headers and a second build of the module. A web worker needs neither, but shares
nothing with the page: it can only be sent bytes.

## Decision

- The task port knows errands: a name, bytes, and a function from bytes to bytes. An adapter that can
  hand them to another copy of the program says so with `runs_errands_apart`, and that copy calls
  `ow_runtime::run_errand(name, input, codec)`. Any other adapter runs the function as a job, which it
  gets without doing anything.
- There are six: the ground of a terrain tile with its picture, the meshes of a built tile, a sound,
  and the pictures of walls, leaves and boards.
- Where errands are run apart, a tile is made in two halves. The errand makes what is large and only
  goes to the renderer. The page makes what it goes on using: doors, signs, lights, streams. The tile
  is there when both are. Elsewhere it is made in one, as before.
- An errand that fails, for whatever reason, is done where it was asked for.
- Blocks of bytes the program sends itself are read with `ByteReader::own_bytes`, which has not the
  limit of 16 MiB that holds for what comes from a stranger.

## Consequences

- Checks compare each kind with what is made in place. Over all 3,069 built tiles the meshes are the
  same.
- What the simulation stands on is still made on the page, for a shape of the physics adapter cannot
  be sent as bytes. It is now the longest step of a tile.
- An errand's bytes are no format to keep: both ends are always the same build.
