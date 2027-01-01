# 1512: A steady view is a setting of four steps

Status: accepted
Date: 2027-01-01

## Context

Boats, slopes and earthquakes make some people ill. Only the shaking of earthquakes could be turned
off.

## Decision

- **Four steps**, each with what the one before has: moves with you; does not shake in earthquakes;
  does not rise and fall with what carries the player; the horizon is drawn.
- The height of the camera follows slowly on water and sooner on land, is never more than 0.9 m
  from where it would be, and learns how fast the way climbs. The client alone does this. On foot
  and in the air nothing is smoothed, for there the height is all that is to be seen.
- The horizon is two short lines at the height the far edge of a flat sea would have, with a dot in
  the middle of the view that stays still, and only for whoever is carried or in the air.

## Consequences

- The old setting is read: a camera that stayed still in earthquakes is the second step.
- What is aimed at does not change, as the smoothing is of the eye's height only.
