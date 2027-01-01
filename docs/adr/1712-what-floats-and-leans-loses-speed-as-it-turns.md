# 1712: Boats and bikes lean into a turn, and boats lose speed in it

Date: 2027-01-01. Status: accepted.

## Context

A boat turned with no lean and as tightly at speed as at a walk, and it ran on for 40 s once the
power was off. A kayak ran on for over a minute. A motorbike faced a new way at once, before it had
leaned. An electric car rolled on for more than two minutes.

## Decision

- Each has the limit that its real kind has: a boat and a jet ski turn with at most about as many g
  as their rules say, take a moment to swing, heel over and are slowed by the turn and by the waves
  they push. Above 9 m/s a bike turns only as far as it leans by then.
- A jet ski with the power off still answers its bars a little, where a real one hardly does:
  otherwise a beginner who lets go in fear runs straight on.
- The motor of an electric car slows it once the power is let go, and charges the battery.

## Consequences

- All of it is part of the shared models, so the server, the player's side and recorded plays agree.
- Replays of boats, bikes and electric cars from before come out otherwise.
