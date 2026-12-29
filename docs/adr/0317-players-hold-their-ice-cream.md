# 0317: Players hold the ice cream they eat

Status: accepted
Date: 2026-12-29

## Context

People of the street hold the ice cream they bought (0315). A player who ate one from their bag had
it vanish.

## Decision

- Whoever eats an ice cream feels better at once, as before, and holds it before their chest for
  `street.ice_cream_lasts_s`. Its colour follows from their number, as for everybody else.
- What they had in that hand is not drawn meanwhile. It is still theirs to use.
- The ice cream is gone when they drive, ride, swim, are carried or go down.
- An ice cream is not kept in saved games: its good was done when they began it.

## Consequences

- No message changes: it is the thing carried of 0315, by a player.
- `check_ice_cream` has the player eat one and asks that one more is held.
