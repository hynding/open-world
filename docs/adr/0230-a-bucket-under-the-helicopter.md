# 0230: A bucket under the helicopter swings on the server and weighs nothing

Date: 2026-12-27. Status: accepted.

## Context

Trees burn, and the fire brigade comes by road. The hills behind the Palisades have few
roads, and fires there are fought from the air. The helicopter had nothing to do but fly.

## Decision

- Every helicopter can let a bucket down on a line of ten metres. It fills while it is
  under water, in the sea, a pond or a pool, and puts out the trees its water falls on.
  From too high the water comes down as mist and does nothing.
- The bucket is a pendulum moved by plain arithmetic in `ow-flight`, on the server alone.
  It passes through walls: a line that catches on things would need a rope in the physics
  engines, for little that a pilot would miss.
- It does not weigh the helicopter down. The client works out ahead of the server how
  the player's helicopter moves, and would have to know how full the bucket is.
- The bucket and the falling water are figures of their own. The client draws the drops,
  as it does those of a hose, so that only the place where they land is sent.
- The keys are those that do nothing else in a helicopter: gear lets it down and winds
  it in, and strike lets the water go.

## Consequences

- Play messages are version 53.
- A bucket is not saved, nor handed to a neighbouring server: it is wound in when the
  pilot leaves, lands or crosses over.
