# 1354: What is brought in becomes a mod, and its solids are worked out

Status: accepted
Date: 2027-01-01

## Context

A server knows only the `solid` lines of a model (0580). Nobody will write them for forty houses of
a city model.

## Decision

- **`ow-mod-maker` writes the mod** out of what the import port gives: the things in it are put
  together in up to 30 parts of up to 120 m, each a file and a model, and each part has a `place`
  line.
- **Solids are boxes**, found by filling the shape with small cubes and putting those together as
  few boxes as there is room for, turned the way the longest walls run. Cubes grow until the boxes
  are few enough. An arch stays open and a house is one box.
- A box longer than a mod allows is cut. What is more than 100 m from the origin of its part is seen
  and not solid, and that is said.
- **What it writes, it reads again** as the game would, before anybody gets it.

## Consequences

- A whole district does not fit in a mod. `--around` takes a part of one.
- Rooms inside are open only where the walls are thicker than the cubes are wide.
- Who made the data is in the `by` and `about` lines, which players see.
