# 0096: Drivers pass someone slow on the other side of the road

Date: 2026-12-25. Status: accepted.

## Context

On a street with one lane each way, one slow car or rider held up everyone
behind for as long as the street went on. Cars went round only what stood
still.

## Decision

- A driver kept back for 1.5 seconds by something that goes their way at less
  than 0.6 of the road's usual speed may pass it on the other side.
- They work out how far they go and how long it takes, from how fast they
  pick up speed, until they are back in their lane. They begin only if the
  road is straight and level enough to see that far, it has no stop line or
  end before then, whoever comes the other way is still 25 metres off at the
  end of it, nobody is passing them, and there is a gap to pull back into.
- They look again all the time. While still behind it, one who has no room any
  more drops back. Once beside it they go on, and whoever comes brakes, as
  they do for anyone on their side of the road.
- Buses do not pass. Roads with more lanes each way are as they were: drivers
  move over.

## Consequences

- Most city streets are too busy or too short to pass on, as in life. It is
  seen on longer straight ones, behind a player who dawdles.
- `check_pass` has a player drive at 2 m/s down a street and be passed.
