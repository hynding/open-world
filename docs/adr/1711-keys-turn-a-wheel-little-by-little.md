# 1711: Keys turn a car's wheel little by little

Date: 2027-01-01. Status: accepted.

## Context

A key turned the wheel of a car all the way at once. Someone who keeps to a lane with keys at 100
km/h was off by 1.7 m on average and left the lane on every try.

## Decision

- The player's own side eases what the keys ask of the wheel: 30% at once, and the rest in 0.3 s
  plus 0.04 s for each metre per second. Let go, the wheel comes back in 0.15 s.
- Only keys are eased, and only in a car. Sticks, tilted phones and touch say how far themselves.
  Bikes lean and boats swing first, so they are slow enough of themselves.
- It can be turned off beside lane keeping.

## Consequences

- The same driver is off by 0.3 m and keeps the lane on every try. Nothing changes on the server.
- A script that taps A or D for a fixed time in a car turns less than before.
