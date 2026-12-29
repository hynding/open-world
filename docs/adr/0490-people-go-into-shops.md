# 0490: People go into shops

Date: 2026-12-29. Status: accepted.

## Context

Shops had a keeper and no customers but players. Nobody on the street ever went in at a door, though
the plan has people run errands, eat and shop.

## Decision

- Of those who walk by an open shop within 12 m, some go in: up to the door, through it, to one of
  two places beside the counter, and out again. Three in four come out with a bag, or a cup from
  a cafe, in their hand (`Appearance::Carried`, as an ice cream is).
- Who goes in, for how long and whether they buy follows from the numbers of the person and the shop.
  Food and coffee draw most around breakfast, lunch and dinner.
- It is one more kind of what people stop for (`Music` in `town/buskers.rs`), so that whatever asks
  whether somebody is free goes on being right. All that is decided is decided twice a second in
  `town/doings.rs`; only the walking is done every tick.
- The place before the counter is left for a player, who is served from the door as well.
- Nobody crosses a road or a building for it. Shops too shallow for a counter have no customers.
- The numbers are `daily` rules.

## Consequences

- What people buy does not leave the shelves, and they do not pay: a shop's stock is the players'.
- Someone in a shop when something frightens them stays in it. Whoever was knocked down in one gets up
  and goes out by the door.
- Messages, saves and tiles are as they were.
