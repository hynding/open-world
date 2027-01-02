# 1520: Car parks get their solar roofs and barrier arms from their own shape

Status: accepted
Date: 2027-01-01

## Context

Many car parks by the sea have roofs of solar panels over the bays, and an arm across the way in.
The map knows of neither, only the outline of the car park and the lanes that lead into it.

## Decision

- Solar roofs are laid when tiles are made (`ow_built::add_sun_roofs`), over rows of bays that are
  long enough, clear of trees and roads, in a share of the larger car parks. They are written as the
  structures tiles already hold.
- Barrier arms are not written at all. `ow_built::car_park_gates` works out where they stand from
  the tile, so that the server and the client would find the same ones. Only some car parks have
  them, and two car parks that share a way in have one.
- An arm goes up for whatever drives up to it and comes down behind it. Nobody waits for it and
  nobody pays: cars do not stop for it, for it opens in time. Whoever is too fast breaks it off, and
  it is there again some hours later. The arm itself stops nothing.

## Consequences

- No format changed, but built tiles have to be made again for the roofs.
- What is broken is not saved.
