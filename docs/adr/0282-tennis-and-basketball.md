# 0282: People play tennis and basketball on the map's courts

Date: 2026-12-28. Status: accepted.

## Context

The feature list asks for sports (INT-07). Volleyball on the beach was the only game, at two
places written down by hand. Since record 0281 the tiles know where the courts are.

## Decision

- `ow-games` has two more games. In tennis two people serve, rally and score as the rules say,
  with faults left to one serve. At a basket three people take turns to fetch the ball, dribble
  and shoot; two points from beyond the arc, and eleven win.
- As with volleyball every place is always filled, and a player who joins takes one over. The use
  key joins and leaves and the push key plays the ball, toward where the player looks.
- `ow_built::game_courts` gives the courts of a tile that are as large as their game wants. The
  server lets a share of those near players be in use by day while it is dry, three at once at
  most, since a game is sent to all who see it.
- A racket is a solid that is carried, as a spade is.

## Consequences

- Play messages are version 59 for the racket.
- People come when a player is within 130 m, so from far away courts are empty.
- The volleyball of the beach is played on the map's courts too, whose nets the tiles have.
