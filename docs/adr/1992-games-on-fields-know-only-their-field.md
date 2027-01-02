# 1992: Soccer and baseball are games that know only their field

Status: accepted
Date: 2027-01-02

## Context

The map has soccer fields and diamonds, and nobody played on them. Tennis, basketball and
volleyball are played by games in `ow-games` that know only their own court.

## Decision

- `ow_games::Soccer` and `ow_games::Baseball` are such games. Every place in them is always filled.
  A player who joins takes the place of one of them and gives it back on leaving.
- A field of the map may be smaller than a full one. The lines, the goals and the bases follow it by
  one scale, and a field far too small is left empty.
- Six play six at soccer, and nobody who joins keeps a goal. Nine are in the field at baseball and
  four bat in turn; whoever joins bats and runs.
- The game runs on a level plane. Who plays and the ball are put on the ground below them.

## Consequences

- The score of a game is not kept when everybody near has left.
- Baseball has no stealing of bases, and the side that bats never changes places with the field.
- Football fields stay empty.
