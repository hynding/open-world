# 1340: A lift lets people out before it goes on

Status: accepted
Date: 2027-01-01

## Context

The lift in a building of flats is one cabin for everybody in the building. As soon as it was wanted
on another floor its doors shut, or never opened: with two players in it who had pressed for two
floors, the first was carried past theirs. Whoever had called it and stood before it had the same.

## Decision

- Wherever it comes to, and wherever it is called from, its doors stand wide open for at least 4 s,
  whoever waits elsewhere. Without anybody waiting they stand open for 7 s, as before.
- A call from the floor it is on comes first.
- The roof comes last: everybody in the cabin is let out there.

## Consequences

- A lift with several in it takes a few seconds more for each floor.
- Nothing that is sent or kept has changed.
