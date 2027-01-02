# 1114: A lift may get stuck, and a bell brings help

Date: 2026-12-31. Status: accepted.

## Decision

- One ride in 25 stops between two floors (`lift.sticks_share`). Which one follows from the seed
  of the world and the ride, not from chance at the moment.
- Whoever is inside is told, and rings for help with the key for use. It then goes on after 20 s,
  and after two minutes if nobody rings (`lift.helped_in_s`, `lift.stuck_s`).
- It is apart from a power cut, in which lifts creep on by the standby engine.

## Consequences

- Checks and scripts that count on a lift set `lift.sticks_share` to 0.
- Nobody comes to the door: the help is only told.
