# 0403: The piles of piers break

Status: accepted
Date: 2026-12-29

## Context

Piers stand on piles that were part of one solid mesh with the deck. A boat that ran into one
stopped, and nothing more came of it.

## Decision

- Each pile of a pier over the sea is solid by itself, and has a number from its building and its
  place among that building's piles, from 2^25. It is kept in the damage book as
  `ObjectKind::Prop`, so neither messages, saves nor tiles change.
- Boats, jet skis and blasts break them by the same energy rule as poles. A broken one falls in
  three lengths of timber, which float, and is no longer drawn.
- The hull loses the speed that the breaking took, and keeps the rest.

## Consequences

- The deck stays up however many piles are gone. A pier has hundreds, and one that fell with people
  on it would need the rides and stalls on it to fall as well.
- Broken piles stay broken until the world is reset.
- `check_pile` rides a jet ski at strong and at weak piles, on every engine.
