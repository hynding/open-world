# 0300: Ice cream trucks go round slowly and stop for whoever waits

Date: 2026-12-29. Status: accepted.

## Context

Food trucks (0295) stand where they sell. On warm afternoons an ice cream truck goes along the
streets where people live, is heard before it is seen, and stops when somebody wants something.

## Decision

- The rule set `ice_cream` says when they are out: 13:00 to 19:30 in dry air of at least 15 C.
- One is a car in traffic with stops of its own, as the garbage truck is (0298), by the same
  code. It goes at 4.5 m/s. It stops once on each street with houses, and wherever a player
  stands still at the kerb on its right side, with its window beside them. It stands 20 s, or
  up to 90 s while somebody is before the window, and stops once for each place on a lane.
- It stops in its lane, which is often a parked car away from the kerb, and whoever is within
  8 m is told to go up to the window. The use control there buys an ice cream, a new item to eat later. It is no shop with a
  list, since it sells one thing.
- Two stand-ins, on its way and with its window open, are all that clients are told. The tune
  plays while it is on its way. It is a march made up for it, in the recipe `Chimes`.
- Play messages go to version 62 for the stand-ins.

## Consequences

- `check_ice_cream` waits for one at the kerb, buys from it, sees it go on, and sees none in the
  morning.
- People who are not players do not buy from it yet.
