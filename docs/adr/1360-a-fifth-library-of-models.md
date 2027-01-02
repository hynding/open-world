# 1360: A fifth library of models, for harbors, beaches and streets

Date: 2027-01-01. Status: accepted. Adds to 1290.

## Context

The plan asks for some 3,460 models and the library had 879. What one still missed most was what
belongs to a harbor and to a beach, statues other than three, and carts in the streets.

## Decision

- 203 models join the end of the library, in five themes of the editor: docks and harbor; beach life;
  statues and fountains; carts and street trade; seats, plants and signs in the street.
- Statues of people are put together from one cast figure by its joints, so that each is a pose and
  not a model of its own.
- 150 of them can stand outdoors in the world, as rows of the `OutdoorKind` table. The others are in
  the editor, and some small finds on the tide line.

## Consequences

- Play messages and built tiles get new versions, as both sides must know the numbers.
- `OutdoorKind` is written in one byte after the 33 kinds of things along streets. Eight more fit.
  Whoever adds a ninth writes the kind in a byte of its own, with a new version of the tiles.
