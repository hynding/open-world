# 1752: Dirt is in the strength of a car's paint

Date: 2027-01-01. Status: accepted.

## Context

Cars that get dirty need a picture of it, for everybody, without another number in every update.

## Decision

- A car has a dirt from 0 to 1. It grows with the way driven, sooner off the road and in the wet,
  and rain takes some of it off. The rules are `dirt.*`.
- The fourth number of a car's colour, which was always 1, says how clean it is, from 1 down to 0.5
  in five steps. Who draws the car turns it back to 1 and mixes dust into the paint, more the lower
  down, and none into windows and lamps.
- Under the arch of a car wash the driver pays from their seat, and the dirt goes while the car
  stands there.
- Dirt is kept in saves and goes along when a car is driven to another server.

## Consequences

- A car is drawn anew at most five times on its way from clean to dirty.
- The versions of saves and of messages between servers go up. Cars of older saves are clean.
- Whoever compares colours of cars must leave the fourth number out.
