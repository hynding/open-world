# 0721: Front gardens go by the style of the house

Status: accepted
Date: 2026-12-30

## Context

Along the front of a house stood a hedge, shrubs or nothing. Most gardens here have beds of
flowers, or succulents and stones in place of a lawn, and on many walls there is bougainvillea.

## Decision

- The table of styles says how often a house has a hedge, shrubs, a bed of flowers or a dry bed,
  and how often something climbs its wall.
- What grows in a bed is a table in `ow-built/src/garden.rs`: roses, daisies, geraniums, lavender,
  lilies of the Nile, birds of paradise, agaves, aloes and blue fescue, each with its height, its
  colours and the days it flowers.
- It stands on the ground as the tile knows it at the corners of the building. Before, hedges stood
  at the building's base, which is its foundation about 0.6 m down, so hardly any could be seen.
- It grows along up to four walls that look the same way as the one with the front door, since few
  houses have a front in one piece. About 60,000 of the region's 80,000 buildings have something.
- Nothing of it is solid or in the tiles, and it is drawn only for the nearest tiles.

## Consequences

- Beds are drawn as simple leaves and flower heads. They are made to be seen from the pavement.
- Hedges and shrubs stand at other houses than before, since the shares changed.
