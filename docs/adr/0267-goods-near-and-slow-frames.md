# 0267: Goods only near by, and more tiles with a slow frame

Date: 2026-12-27. Status: accepted.

## Context

A browser tab on a machine with no graphics card needed over fifteen minutes to load a street of
downtown Santa Monica. Two causes were ours. The goods in and behind the windows of every shop of
a tile were drawn as soon as the player was near the tile: up to 1.1 million of the 1.6 million
corners of one tile, and a third of the frame. And only so many tiles, plants and drives are taken
in with a frame, so that no frame is long: where every frame takes seconds anyway, that only made
loading take as many times longer.

## Decision

- The goods in a shop's windows are drawn from 90 m, those inside from 32 m, for each shop on its
  own, and kept until 1.3 times as far. They cast no shadows. One tile's are made at a time,
  beside the frame.
- When frames take a fifth of a second or more, twice as many tiles as with the last are asked
  for and taken in with each, up to eight times as many, and plants, grass and drives get as many
  turns. Quick frames halve it again. Scripted runs, whose frames stand for a tenth of a second or
  less, are not changed by it.

## Consequences

- The street loads in 55 frames where it took 74.
- A machine that draws well sees no difference but fewer triangles.
- Chromium draws WebGPU without a graphics card some fifteen times slower than the driver the
  desktop client uses for that. Times taken there say nothing about players' machines.
