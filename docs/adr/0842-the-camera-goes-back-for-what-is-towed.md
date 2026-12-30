# 0842: The camera goes back for what is towed

Date: 2026-12-30. Status: accepted.

## Context

The camera behind a car stood where the trailer was, so its driver saw neither the trailer nor
the car on the hook.

## Decision

- The client knows from what the server shows whether something is on the hitch of the car it
  follows: a trailer or a hung car whose end is where the hitch holds it. No message says so.
- The camera stands further back by the length of what is towed, and goes there at 4 m/s.
- On small screens the line with a vehicle's speed lies over the small map and not under it,
  where prompts and bars are.

## Consequences

- Something parked exactly behind a car, end to end, counts as towed for the camera only.
