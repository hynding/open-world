# 0195: Whales leap and sea lions haul out

Date: 2026-12-26. Status: accepted.

## Context

The catalogue's marine life (LIF-07) swam, came up to breathe and did nothing else.
What people go to look at is whales and dolphins leaping, and sea lions asleep where
they came ashore.

## Decision

- An animal that comes up to breathe may leap instead. `Species::leaps` says how
  often, how high and at what angles. The way up and back is that of a thing thrown,
  so how long it takes follows from how high it goes. The splash is drawn where it
  enters the water, from what the client already sees, and makes a noise.
- `HauloutRules` puts sea lions on some beaches, most of all from eight in the
  evening until nine in the morning. The server looks for sand just over the water
  that slopes gently, away from buildings and piers.
- They go when somebody is within `haulout.shy_m`, or when the tide reaches them:
  all together, over the sand and off under water. They do not come back while
  anyone is near that beach.
- They have places of their own, drawn apart from those of other animals, so no other
  animal is somewhere else for it.

## Consequences

- Where they lie is invented. No list of haul-out places is in the data.
- Buoys and breakwaters, where most of the real ones lie, are not on the map.
- The figure is that of the animal in the water. It is propped on its chest, as they
  sit on land.
