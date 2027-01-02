# 0290: People drink at fountains and machines, and parks have picnic tables

Date: 2026-12-28. Status: accepted.

## Context

The map has drinking fountains, vending machines, bollards and information boards. The fountains
stood there with no use, and the others were left out. Parks had grass and paths and nothing to
sit at.

## Decision

- Four more kinds stand along the streets: bollards, vending machines, information boards and
  picnic tables. They are numbered 14 to 17 in the tile, whose format is 15. Older tiles are read
  as before.
- A fountain gives `refresh.stamina_s` seconds of breath and cools whoever is hot. It is offered
  only to someone it would do good, so that a bench beside it can still be sat on.
- A machine puts a bottle of water in the bag for `refresh.bottle_price`, and says so when the
  player is short or the bag is full.
- A picnic table counts as a bench: people sit on its near seat with their back to the table.
- A few machines are made up along main roads, as benches and letter boxes are, where the map has
  none near.

## Consequences

- Tiles are built again to have them. Tables are put in by the builder of the tiles, as no source
  has them.
- What machines sell is one thing. A choice would need a panel, as shops have.
- Nobody sits at the far seat of a table.
