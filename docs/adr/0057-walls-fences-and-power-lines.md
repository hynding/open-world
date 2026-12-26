# 0057: Walls, fences, hedges and power lines stand where the map has them

Date: 2026-12-25. Status: accepted. Adds to 0055.

## Context

The map release in use has walls, retaining walls, fences, hedges and guard
rails as lines, and power poles, towers and the wires between them. None of it
was drawn, and a player could walk through a garden wall that is there.

## Decision

- A built tile lists barriers (a kind, a line on the ground, a height), poles
  (a kind, a place, the ground there, a height) and wires (lines whose heights
  are those the wire is held at). This is version 5 of the format. Older
  versions still read and have none.
- A height the map does not give is that of its kind: `usual_height_m`.
- Barriers and poles are solid and drawn. Wires are drawn, sagging between
  their poles, and are not solid: nothing in play is thin enough for the
  physics to stop on a wire fairly.
- They have a part of a tile's mesh to themselves, since the streets' mesh is
  lit and painted by its own rules.
- Whoever makes the tiles leaves the gaps for roads and gates. The core draws
  what it is given.

## Consequences

- Tiles must be rebuilt to have them.
- Nothing on this list breaks yet: a car stops at a hedge as at a wall.
- An aeroplane flies through a wire.
- Gates are openings with nothing in them.
