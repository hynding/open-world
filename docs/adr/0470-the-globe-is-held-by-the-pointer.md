# 0470: The pointer holds the ground it is put on

Status: accepted
Date: 2026-12-29

## Context

The viewer flew with keys, and a drag turned the head of whoever looked. On the globes and maps
people know, a drag moves the ground itself.

## Decision

- A new core crate, `ow-viewer`, holds what looking at a world from outside needs and no engine
  does: poses, moves, flights, the names of a world and the kinds of map. It stands on `ow-geo`.
- With the first button the ground under the pointer stays under it, from space down to 30 m. Let go
  in motion, it glides on. The second button, or Shift or Control, goes round the middle of the
  view. The wheel comes nearer to what is under the pointer, and a double click flies there.
- Below 30 m, and on the sky, a drag looks round as before. The keys that fly are as they were.

## Consequences

- The moves are plain functions of a pose and two places on the screen, so tests need no window.
- A finger drags and pinches through the camera as before; two fingers do not turn the globe yet.
