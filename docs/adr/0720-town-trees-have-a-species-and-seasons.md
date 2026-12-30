# 0720: Town trees have a species, and the species its seasons

Status: accepted
Date: 2026-12-30

## Context

A tree of the town was a broadleaf, a conifer or a palm. Every street looked the same, all year.
What tells one street of Santa Monica from the next is largely its trees: fan palms on one, figs
that make a roof over another, jacarandas that turn a third violet for a month.

## Decision

- A tree in a built tile has a species of 25 (`TreeSpecies`), three of which are the old kinds for
  sources that say no more. The byte is the one the kind had, so tiles are as large as before.
  This is built tile version 17.
- What a species looks like is one row of the table in `ow-built/src/species.rs`: how it grows,
  leaves, bark, how stout, how high and wide, when it sheds and when it flowers. Nothing elsewhere
  compares species.
- The day of the year dresses a tree: how far its leaves have turned, how full it is, how much of
  it is in flower. Wild plants use the same arithmetic (`ow_math::season`).
- Trees are drawn again for a new day only where they would look different, and one tile a frame.
- Petals and fallen leaves lie under trees within 42 m of the camera, on the ground as it is. They
  are worked out from the tree and the day, so nothing is kept or sent, and everybody sees the same.

## Consequences

- Built tiles of version 16 are refused and have to be made again.
- A bare tree is more triangles than a full one near by, because its limbs show.
- Rules that ask whether a tree is a palm still ask its kind (`Tree::kind`).
- A tree does not grow while played, and fruit is only seen, not picked.
