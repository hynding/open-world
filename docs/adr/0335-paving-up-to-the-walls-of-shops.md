# 0335: The ground before shops and offices is paved up to their walls

Date: 2026-12-30. Status: accepted.

## Context

The map has streets with their pavements and the outlines of buildings, and nothing of what is
between them. Downtown a strip of a few metres was left there, on which the aerial picture showed:
a blur of grey, brown and green right at the feet of whoever walked past the shops.

## Decision

- Before a building that is no house, or in which somebody trades, the ground is paved from the
  wall to the pavement of the street it looks on, when that is at most 12 m away, and round the
  corners between two such walls. What is farther stays as it was: a garden or a car park.
- It is worked out from the built tiles by the client and drawn as the drives of houses are, out
  to 260 m. Nothing is stored, and it is nothing to the server, for the ground it lies on is the
  same.
- A building at the edge of a tile often looks on a street of the next one. So the roads of the
  tiles beside count too, and a tile is looked at again when another arrives next to it.

## Consequences

- Tiles need no rebuild.
- An office with a lawn before it has paving in the game.
