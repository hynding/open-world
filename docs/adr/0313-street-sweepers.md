# 0313: Street sweepers

Status: accepted

## Context

Garbage trucks made one morning of the week in each neighbourhood unlike the others. Streets
here are swept by the week as well, on another day.

## Decision

The rule set `collection` also says when streets are swept: two working days after the bins, so
that a sweeper never meets bins at the kerb. A sweeper is a car in traffic (`Ride::Sweeper`)
that keeps to the kerb of streets with houses and goes along them at 2.8 m/s. Drivers go round it
as they do round anything slow. Two of them come out at least 600 m apart.

It has a stand-in of its own, and a sound of its own for its fan and brushes.

## Consequences

- `check_collection` watches one sweep a street, and sees that none comes on another day.
- Nobody parks along a street in the hours it is swept. Cars leave before and come back after,
  while no player is within 70 m of them, so that nobody sees them vanish.
- Its brushes do not turn, and the road looks the same behind it.
