# 0183: A few buildings are unfinished

Date: 2026-12-26. Status: accepted.

## Context

The catalogue has buildings under construction among their states (STR-12). The
map has every building as finished, and no source used says where anything is
being built.

## Decision

- As a built tile is read, about one in sixty of its larger plain buildings
  becomes a building site. Which ones follows from where they stand, so that the
  server and every client choose the same and nothing is sent.
- Buildings in use are left alone: any with a shop, a name on the map, a landing
  place or a neighbour joined on, and any whose hoarding would come within four
  metres of a street or stand on a slope.
- A site is made of what tiles already hold. Its floors and its crane are decks
  (0082), the first of them where the building was in the list, and its hoarding
  is a fence with a gate. They are solid, can be stood on, climbed over and
  knocked down with no code of their own.
- Piles take the colour of what they carry, in place of always being wood.

## Consequences

- Built tiles do not change and need no rebuilding.
- These places are invented, not reported. `ONE_IN` in `works.rs` sets how many.
- A tile for far away holds fewer shops and names, so that now and then a
  building looks unfinished from afar and is finished close by.
- Nobody works on the site yet, and nothing on it moves or is ever completed.
