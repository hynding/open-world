# 0052: Things along the street stand where the tile says a street would

Date: 2026-12-25. Status: accepted.

## Context

Pavements were bare. The map has some benches and hydrants, unevenly, and
they are not in the tiles.

## Decision

- `ow_built::fittings` puts benches, litter bins, hydrants, letter boxes,
  parking meters and bus shelters along the pavements of main and minor
  roads and a few along streets with houses, and a stop sign wherever cars
  stop at no lights. Everybody who holds the same tile works out the same
  ones.
- They stand in line with the street lights, clear of trees, buildings and
  roads that cross, with people walking between them and the kerb.
- Each has a number in its tile that does not hang on what else is there. The
  numbers begin past those of the street lights, so the damage book keeps
  both as props, saves them and sends them to players with no new message.
- They are drawn in the mesh of the light posts, which is drawn again when
  one comes down. Each is solid as a post is, and breaks off its fixings at a
  share of its weight.

## Consequences

- A tile costs one mesh and one draw as before.
- A bench or a shelter is run into as an upright cylinder about its middle,
  not along its whole length.
- Nobody sits on a bench or waits for a bus yet, and a hydrant gives no
  water.
