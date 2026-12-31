# 1032: Rides say when they leave, and are seen from where they look best

Date: 2026-12-31. Status: accepted.

## Context

After getting on, a player sat for up to half a minute with no word of whether anything would
happen, and then had a line about getting off in the picture for the whole ride. The view stayed
as it was at boarding: at the side of a coaster train, or facing the mast of the drop tower.

## Decision

- While a ride stands, it says in how many seconds it leaves (`Ride::leaves_in_s`). On the way
  the line about getting off is shown for the first 8 s and the last 12 s only.
- The view comes round once to face ahead when somebody sits down on a train or carousel. On the
  drop tower it is 1.9 rad round from there, outside and beside the riders, since the mast is
  right behind them.

## Consequences

Players may still look anywhere: the view comes round once, not all the time.
