# 0790: What takes long about a tile is worked out beside the tick

Status: accepted.

## Context

An ordinary tick takes a millisecond or two, also with eight players on a server. What players
noticed were single ticks of 50 to 120 ms, all of them searches through a whole tile that were
made in the tick the first time something was needed: where the mail is left, the ways from doors
to the street, the bays of car parks, where a market can be held, and snakes that looked at every
footpath and every building of every tile.

## Decision

- **`BuiltWork` holds what is asked of a whole tile**: the stops of whoever brings the mail on foot
  and the front paths of houses are two more steps of it, and the bays of car parks are kept in
  `ParkingRoom`. The town takes them from there.
- **A search that depends on what stands around goes in turns, counted and not timed.** A market is
  looked for on one footpath a tick, and chosen once all are looked at. A recording or another
  machine does the same in the same tick.
- **What is asked about a place first passes over what cannot be near it** (0791).
- **A mesh on a static body may weigh nothing.** The physics port says so: nothing static moves, and
  to weigh the triangles of a tile took up to 26 ms.
- **`PeerView::updates` walks along what is there and what was sent together**, both being in the
  order of their identifiers, in place of looking each up.

## Consequences

- A market is found up to a second later than before, by when nobody is near enough to see it.
- New code that has to look at all of a tile adds a step to `BuiltWork`, and does not keep a list of
  tiles it has looked at by itself.
- No message, save, recording or tile changed.
