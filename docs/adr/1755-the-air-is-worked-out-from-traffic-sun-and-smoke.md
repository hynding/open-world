# 1755: The air is worked out from traffic, sun and smoke

Date: 2027-01-01. Status: accepted.

## Context

The phone told the weather and nothing of the sea or the air. A live source for either waits for a
decision.

## Decision

- How clean the air is, is an index from 0, in the grades people know from weather reports. It comes
  from the cars on the road, the sun, the wind, rain that washes it out, and trees that burn near by.
  The rules are `air.*`.
- The sea's warmth on the phone is the one that cools swimmers.

## Consequences

- Both are simulated, and a source of real measurements can replace either behind the same lines.
