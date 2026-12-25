# 0132: Shots are points that the core flies

Date: 2026-12-25. Status: accepted.

## Context

A ball of paint at 80 m/s crosses more than a metre in a tick. As a physics
body it would need continuous collision on every engine, and what it hit would
differ between them.

## Decision

- What is thrown or fired is a point with gravity, drag and wind (`Shot` in
  `ow-flight`), stepped by the core.
- Each tick its way is tested against people, players, solid things by one ray
  and the terrain from its own data. The nearest counts.
- It bounces by its catalogue entry, pushes what is loose, and lies where it
  comes to rest until someone picks it up or `shot.lies_s` has passed.
- Paint leaves marks for `shot.paint_s`. It reaches other players always;
  things that smart do so only if the strike rules let players hurt each other.

## Consequences

- Shots come out the same on every engine, the null one included.
- A shot meets people where they are now, not where a distant player saw them.
- Shots pass by animals, and do not break or go through anything.
