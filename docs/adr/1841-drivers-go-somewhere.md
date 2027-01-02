# 1841: Drivers go somewhere, by the way that takes the least time

Status: accepted
Date: 2027-01-02

## Context

A driver in traffic took any of the roads at the end of theirs. Nobody was on the way anywhere,
main roads carried no more than side streets, and when a street was shut nobody went round it.

## Decision

- Places to go to are where roads lead out of what is loaded, and some streets in it: up to 14 and
  8 in each square of 2 km. Main roads are gone to more often.
- For each place the time from every lane is worked out over the whole net (`ow_traffic::RoadNet`).
  A driver keeps only the place, and takes at each junction the lane from which it is the least
  time. They do not keep a route, so nothing has to be planned again when something changes.
- One place is worked out in a tick at the most, and all of them again every 20 s. Standing cars
  count as time, so a jam is gone round by those who have another way.
- A street that is shut (`Traffic::is_shut`), as by the tape of a crew, is no way at all. Whoever
  stands in one turns round
  after 6 to 16 s, where there is a lane back and nobody comes along it.
- Every driver guesses the time a little wrongly (`journeys.guesses_within_s`), or all would take
  the same street.
- Drivers get into the lane they need before the junction.
- Buses, bicycles and vehicles with an errand find their way as they did.

## Consequences

- The rules are `journeys.*`. With `journeys.share` at 0 drivers wander as before.
- Traffic still exists only around players, so a journey ends where the car leaves their
  surroundings, and not at a door.
- Nothing is sent or saved. Chance is mixed with `chance.draw`, so experiments and replays keep
  working. A recording made before this plays back with other traffic.
- Anything that closes a street only has to make its lanes count as shut.
