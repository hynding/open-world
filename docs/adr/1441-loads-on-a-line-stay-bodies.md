# 1441: What a helicopter lifts stays a body in the physics

Date: 2027-01-01. Status: accepted.

## Context

A heavy helicopter that lifts nothing is only a larger one. A bucket of water under a helicopter is
reckoned by itself and knocks against nothing.

## Decision

G in a helicopter that flies hooks up the nearest loose thing or car without a driver that is within
reach of a 9 m line, and lets it go again. What hangs there stays the body it was: the line pulls on
it like a spring that only pulls, with the same arithmetic as a tow rope, and it swings and strikes
what is in its way. The helicopter takes on the weight it feels on the line, smoothed over a third of
a second, as mass. What is heavier than `helicopter.lifts_kg` or `heavy_helicopter.lifts_kg` stays
where it is, and the line parts above `sling.breaks_n`. A bucket and a load are not carried at the
same time. Whoever takes up somebody's car in sight of others takes a car, as the law sees it.

## Consequences

- The light helicopter lifts 260 kg: bins, crates and benches that are loose, but no car.
- With an adapter in which nothing collides there is nothing to lift.
- A car with somebody in it is not lifted. Boats and aircraft are not either.
- The load does not pull the helicopter aside, only down.
