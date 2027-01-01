# 1341: Whoever leaves on the way comes back beside it

Status: accepted
Date: 2027-01-01

## Context

The place of whoever leaves a server, or whose line drops, is kept. That was where their body was at
that moment: on the track behind a tram that went on, in the air where the car of a big wheel had
been, inside the wall beside a lift, four metres up beside a tree, or in the locked flat of somebody
they had visited. They came back on the tracks, under the pier, or shut in.

## Decision

- What is kept is where they would stand if they got off at that moment
  (`PlayServer::kept_place`): by the nearest door of a bus, tram or train, at the foot of a wheel,
  on the platform of a ride, at the end of the lift they were in, under the branch, in the hall
  before a flat or the doors of its lift, before the street door of somebody else's home.
- The building of flats they come back to has its street door opened for them, and they wait for its
  floors as they do for those of their own house.
- The same goes for what is written down for a server that is started again.

## Consequences

- Whoever has something carry a player adds to `kept_place` where they would get off.
- A ride is not gone on with after a dropped line: its seat is free at once.
- Who sat in a car or flew is as before (ADR 0201, ADR 0157).
