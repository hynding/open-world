# 0337: Murals are painted on the side walls of low shops

Date: 2026-12-30. Status: accepted.

## Context

Low shops have long side walls on alleys and car parks that were stucco with a
row of windows. Santa Monica and Venice paint such walls. The map knows of no
mural, and pictures of real ones belong to their painters.

## Decision

- **A wall is found from the tile**, so that clients and the server agree
  without a word: the longest side wall of a low shop that has a street near
  by, is neither its front nor its back, and has nothing built before it. Two
  in five of those have one.
- **Six pictures of our own** are drawn from flat shapes, fitted to the wall's
  length and height and varied by the building's own number: an evening by the
  sea, whales, poppies, a pattern of squares, stripes with two words, and a
  hummingbird. There is no texture and nothing to load.
- **Where a wall is knocked in, the paint is gone too**: each shape is cut
  round the hole.
- **The windows of a painted wall are painted over**, and cannot be broken.
  The others of the building keep their numbers, so older saves stay right.

## Consequences

- About 240 walls in this region have one. The most on one tile are some ten
  thousand triangles, drawn only from the finest level on.
- No tile, message or save changes.
