# 0136: A car tows another

Date: 2026-12-25. Status: accepted.

## Context

A rope tied loose things to cars (0134), and not two cars to each other. Every
car but the one that is driven stands with its brakes on.

## Decision

- A rope ties to the nearer end of a car, and both ends may be on cars. A car
  parked at the kerb becomes one that can move once it is tied.
- A car on a rope whose other car is driven lets its brakes go and steers along
  the rope. It brakes when the rope is slack and it still rolls, so that it
  does not run into the car ahead.
- C with E by a tied car unties it. E alone still gets in.
- The rope between two cars is stretchier than one that drags a crate, and
  parts at a higher pull. Both are `handling` rules or limits beside them.

## Consequences

- Nobody has to sit in the car behind.
- Motorcycles, boats and aircraft still cannot tow.
