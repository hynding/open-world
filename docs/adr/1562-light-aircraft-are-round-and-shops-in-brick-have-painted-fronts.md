# 1562: Light aircraft are round, and shops in brick have painted fronts

Date: 2027-01-01. Status: accepted.

## Context

The light helicopter waits where a game starts, and had eight flat sides. The front of a shop covers
the windows its wall would have with a patch of the wall's colour, which was a white hole in a wall of
bricks.

## Decision

- `loft.rs`, made for the jet, draws both light aircraft too. `smoothed` puts more ovals on smooth lines
  between those given, and light follows a body along its length as well as round it.
- The patch round a shop's windows is of painted boards with panels where the wall is of bricks, boards
  or shingles. Which paint follows from the shop's number. Plain walls stay as they were.

## Consequences

A light helicopter has a few thousand triangles instead of a few hundred. There are few of them.
Panels add at most twelve triangles to a shop.
