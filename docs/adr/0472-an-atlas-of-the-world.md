# 0472: The names and borders of the whole world are one file

Status: accepted
Date: 2026-12-29

## Context

Names were on the tiles of the part that is built. From space nothing had a name, and only what
was near could be found.

## Decision

- A tileset may have a layer `atlas` with one tile, 0/0/0: places with a kind, what they lie in and
  the zoom of a web map from which they are shown; borders as lines; and the areas that are built in
  full. Its format has a version of its own, 1. A tileset without one is drawn without names.
- The names of streets and landmarks in the built areas are in it too, for the search. On the ground
  the tiles still write them.
- The search folds letters to plain ones, takes any word of a name, and puts what fits best first,
  then what is important and near for the height of the eye.
- Built areas have a blue outline and their name, so that people see where they can step in.

## Consequences

- The file of the world with Santa Monica is 0.5 MB, read once. A search takes 1 to 2 ms.
- No message, save or tile version changes.
