# 2083: A field says where the ball and the goal are

Date: 2027-01-02. Status: accepted.

## Context

A player who joined a game of soccer was told to run up to the ball and could not see it, and did not know which
goal was theirs or who played with them. At baseball the plate is behind whoever joins, and a strike did not say
what was wrong with the swing. A bicycle beside the field hid all of that.

## Decision

- What a player in a game is told names how far the ball, the goal, the plate or the next base is, and which way.
- On joining they are told the colour of their side and where the goal of the others is.
- `BaseballEvent::Strike` says how far from the right moment the swing was, and the player hears "too early" or
  "too late".
- While somebody is in a game, its words come before those of vehicles near by, as the use key leaves the game
  first.
- A batter has one swing to a pitch. Before, a second and a third were possible, and whoever kept pressing hit.

## Consequences

A pilot who hovers below 3 m is likewise told how to set a helicopter down, and not of what could be let down
from it.
