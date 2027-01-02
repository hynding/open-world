# 0229: Horses wait at stables, and carry a rider as a bike does

Date: 2026-12-26. Status: accepted.

## Context

The feature catalogue has horses to ride (LIF-09). A horse has four legs, but what a
player feels is a pace, a turn and a stop. The two-wheelers already have all that goes
with being ridden: getting on and off, being led on the client, being handed to a
neighbouring server, running into things and into people.

## Decision

- A horse is one more craft beside the motorcycle, moved by its own `HorseRules`: a walk
  while crouching is held, a trot, and a gallop while sprinting is held. It holds that
  speed up and down hill, turns where it stands, goes as well on grass as on a road,
  wades, and stops of itself before a wall or deep water. Its rider is never thrown.
- Where horses wait is part of a session's configuration, as the courts and cab stops
  are: a `Stable` has a place, a direction and a number. They are put out when somebody
  comes near. One that is left behind goes home once everybody has gone.
- A horse is a figure of its own. The client draws its legs apart and steps them by how
  far it has moved, so that nothing about the gait is sent.
- The beat of its hooves is made from the sounds of steps there already are.

## Consequences

- Play messages are version 52. Messages between servers are version 9, with the coat of
  a horse that is handed over.
- A horse belongs to its stable: it is not saved with a game, and nobody can sit behind
  its rider.
- Horses stand still while nobody rides them.
- Since 2026-12-27 a horse at a trot or faster jumps with the key for jumping, some 1.25 m
  high: over low walls and guard rails, not over a garden fence. In the air it cannot turn.
