# 2151: What stands by a place is looked up by where it is

Date: 2027-01-02. Status: accepted.

## Context

Every player is asked in every step whether there is a bench, a fountain, a machine, a tree with fruit
or a manhole in reach. Each of these questions went through everything that stands near any player, or
through every tile that is held. With 64 players spread over a town that is some ten thousand things and
250 tiles, asked about 64 times over: a third of the step. Markets, yard sales and snakes looked through
all buildings, trees and paths in the same way.

## Decision

- `damage::standing::Trunks` keeps what can be run into by its key and by the cube of 16 m it stands
  in. `outdoors_near`, `planted_near`, `benches_near`, `of_kind_near` and `crowns_near` give those within
  a distance, in the order of their keys, so that the first or nearest is the one it was.
- A question about one place takes only the tiles round it: `built_tiles_near` for buildings, roads
  and paths, `built_tiles_round` for trees and all else.
- A question about several players works out what they share once, such as the weather round each.

## Consequences

- With 64 busy players a step of the server takes about half the time. What is found is the same.
- New code that asks for what is by a player uses one of these, never `outdoors()`, `benches()`, or
  `built_tiles()` with a distance after it.
