# 0344. The police close the road ahead of whoever drives on for long

Date: 2026-12-30. Status: accepted.

## Context

Police cars follow a player who drives on, and more come the longer it lasts, but all of them
come from behind. On a straight road nothing ever stands in the way of a fast car. The feature
catalogue names road blocks among what the law does (PPL-11).

## Decision

- When two officers or more are wanted after a player who has driven on for 25 seconds, the
  road ahead is closed: a police car stands across each of its lanes, an officer behind each
  and a strip of spikes before it. At most one a minute, and one at a time for each player.
- It is put where the road goes on the straightest from where the player drives, at least 170 m
  on, away from junctions, and only where no player is near enough to see it appear. Where
  there is no such place there is none. A motorway is never closed.
- The cars are cars of the traffic that have come to their place and stay there, turned across
  the lane. So whoever drives behind them waits, a crash into one goes as with any car, and
  once let go they turn back into the lane as they drive off.
- The spikes are those from the shop and lie on the road as if somebody had laid them. A
  player can pick them up. The police drive over them without harm, as they know where theirs
  are.
- Nobody is made to run into it: the player is told 110 m before it, and can turn off, go round
  by the pavement or stop.
- When it is over the cars drive off and the rest is taken up, once nobody is near or after 25
  seconds.
- All of it is in the `law.block_*` rules; `law.block_from` 0 has none.

## Consequences

- A road with more than four lanes both ways together is not closed.
- Traffic queues behind a road block until it is gone.
- Nothing of it is kept in a saved game or passed to a neighbouring server.
