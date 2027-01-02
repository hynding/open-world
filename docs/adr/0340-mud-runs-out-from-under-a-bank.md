# 0340: Mud runs out from under a bank after much rain

Date: 2026-12-30. Status: accepted.

## Context

A steep bank beside a road comes down after days of rain, with a heap of earth and stones. The
feature list also asks for mudflows (TER-08), and nothing flowed.

## Decision

- A bank that comes down after `slide.mud_from_mm` millimetres of rain in three days brings mud. It
  runs out over the road from under the heap, quickly at first, and comes to rest after
  `slide.mud_runs_s` seconds, the farther out the more it rained, at most `slide.mud_reach_m`.
- It is one flat figure (`StandIn::Mud`) that leans as the road does and is drawn anew as it grows.
  The ground itself is not changed. It goes when the heap goes.
- Whoever drives or rides in it is on wet earth, so tyres slip and it holds them back. The edge
  that is drawn is the edge that counts.

## Consequences

- A figure of a new kind goes to the players, so the number of the play messages is 89.
- Mud does not carry anything away, and does not run down a road that slopes.
