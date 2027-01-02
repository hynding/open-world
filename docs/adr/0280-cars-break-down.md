# 0280: Cars break down

Date: 2026-12-28. Status: accepted.

## Context

The feature list asks for breakdowns (EVT-03). Cars in traffic only stopped when somebody ran
into them.

## Decision

- Every quarter of an hour or so an ordinary car with an engine, 35 to 220 m from a player,
  pulls over to the kerb in the outermost lane and stands there. `BreakdownRules` in
  `ow-traffic` say how often, how long it stands and what the driver pays for help. There is one
  at a time, away from junctions, bus stops and road works.
- It is seen by its open hood, a figure of its own placed where the car is, by steam, by
  its driver beside it and by signals on both sides. Those are sent as two signals of one car.
- Others go round it as they go round anything that stands in a lane.
- A player within reach presses the use key, stays for four seconds and is paid. Without help
  the driver gets it going after four minutes.

## Consequences

- Play messages are version 58 for the open hood.
- The random numbers of the traffic itself are not touched, so what drives where stays the same
  until the first car breaks down.
