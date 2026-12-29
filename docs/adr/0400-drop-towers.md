# 0400: Drop towers are rides

Status: accepted
Date: 2026-12-29

## Context

The drop tower on the pier was part of the drawn model and stood still, beside a wheel, a coaster
and a carousel that all move and can be ridden.

## Decision

- `ow_assembly` has `Ride::Drop`: a ring of seats round a mast that follows a list of legs, each
  with a height to reach, how quickly it gathers speed, how fast it goes at most, how hard it brakes
  and how long it waits there. Then it stands so long for people to change.
- Where the seats are follows from the shared play time and the power alone, as with the other
  rides. Nothing about it is sent.
- A rider is `OnTrain` in the play messages, which now reads "on a fairground ride". A kind of its
  own would have changed the message version for a word.

## Consequences

- With the power out the seats stop where they are.
- `check_drop_tower` has a player walk up, ride to the top, fall and be let off, on every engine.
