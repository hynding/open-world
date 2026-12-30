# 0621: Broken pieces look like what they broke from

Date: 2026-12-30. Status: accepted.

## Context

Whatever broke, a wall, a tree or a car, came apart into boxes of its colour. That is what the
pieces are to the physics, and it was also what one saw.

## Decision

- `ow_props::Broken` has nine kinds of piece: concrete, brick in courses, splintered timber,
  shards of glass, bent sheets of metal, logs with bark and rings, leaves, palm fronds and
  cracked plastic. Each is made for the size and one of five looks, so a pile does not repeat.
- The server sends the kind with the size and the colour, as `PrimitiveShape::Broken`. It goes by
  the material a piece is made of, so whoever breaks something new gets this for nothing.
- The client picks the look by the number of the entity, and drops a mesh with the last piece
  that wears it.
- What is knocked off its foot whole, such as a hydrant, a letter box or a sign, is drawn with the
  model it had where it stood. A bench, a shelter and a table come apart instead.

## Consequences

- Pieces still collide as boxes: a shard lies as its box does.
- A piece in the hand or in a net looks the same as on the ground.
