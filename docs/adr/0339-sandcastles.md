# 0339: Sandcastles are parts on the sand, and do not last

Status: accepted
Date: 2026-12-30

## Context

The beach has volleyball, metal detecting and holes to dig, and nothing to make. A castle of
sand is what people do there. The ground of the world is not cut into or raised by players, and
physics bodies for ten small lumps of sand would cost more than they give.

## Decision

- A bucket and spade is an item. Each press of the strike control on beach sand turns out one
  part, in a fixed order that `ow_destruction::castle_part` gives: a keep, four towers, four walls
  and a paper flag. A press within 0.9 m of a castle adds to it.
- Each part is a model of the library, stands on the ground under it and has no body. Whoever
  is within 0.5 m of the middle, a car within 1.6 m, or a blast of 2 kPa makes the whole a heap.
- The sea takes a castle that the tide reaches. It is not kept in saves.
- `sandcastle.*` in the rule set turns it off and says how fast it goes and how long one stands.

## Consequences

- No message, save or tile version changes: a castle is a set of ordinary models.
- Players walk into a castle's outer walls before it falls; at 0.4 m from its middle nobody
  sees that for long.
