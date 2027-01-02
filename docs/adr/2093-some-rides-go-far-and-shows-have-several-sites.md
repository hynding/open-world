# 2093: Some rides go far, and shows have several sites

Date: 2027-01-02. Status: accepted.

## Context

Cab rides ended within a few kilometres, fireworks and air shows were always over one place, and
so nothing ever led a player from one part of a large world to another.

## Decision

- `fares.far_share` of those who are picked up (0.12) want to go farther than the longest usual
  ride, up to `fares.most_far_ride_m` (16 km). Who finds no usual place to go to goes far too.
- A world names several places that fireworks are let off from and that air shows fly at. Each
  event is at the one nearest to somebody who plays.

## Consequences

- With a share of 0 rides are as they were.
- The fare is by distance, as before, so a far ride pays well.
