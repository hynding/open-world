# 2050: A ladder fetches people from roofs and windows

Status: accepted
Date: 2027-01-02

## Context

Fire engines had a ladder that nobody used. People are to be stuck high up for a reason other
than fire, which waits for a decision of its own.

## Options

1. A scripted scene at a few chosen houses.
2. One more kind of far rescue, with the engines, crews and calls there are already.

## Decision

The second. Now and then somebody is locked out on a roof, or cannot leave a room whose door is
jammed and leans out of its window (`far_rescue.roof_calls_an_hour`, `window_calls_an_hour`).
The place is chosen from real buildings near the player that a ladder of `ladder_m` can reach
from a lane. The engine stops beside it, raises the ladder, and a firefighter climbs up and
brings them down. A player can do the same by other ways, and is thanked.

## Consequences

- A new figure, `StandIn::RaisedLadder`, goes over the network, so the play messages have a new
  version.
- Crews close the lane with tape while the ladder is up.
- Roofs that no lane comes near are never the place of a call.
