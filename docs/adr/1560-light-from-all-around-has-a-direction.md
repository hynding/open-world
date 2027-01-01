# 1560: Light from all around has a direction, and corners are darker

Date: 2027-01-01. Status: accepted.

## Context

What the sun does not reach was lit alike from every side, by one number. A wall in the shade, a
ceiling and the ground under a car had the same brightness, so that rooms looked like paper and
things on the ground seemed to float. Pictures at eye level showed this more than anything else.

## Decision

- **Where it comes from.** `EnvironmentDesc::ambient_from` says how much more of the light from all
  around comes from one way than from the other. It adds up to the same light as before.
  `ambient_below` is the colour of what comes from below, where lit ground throws it up.
- **Corners.** `corner_shade` says how dark a place is that hardly sees any of its surroundings, from 0
  for no such shade to 1. How a renderer finds such places is its own matter, and one that cannot
  leaves it out.
- **Who decides.** `SkyLayer` gives all three: more from above and from the sun's side on a sunny
  street, less so under a roof, where corners are darkest. Under a roof there is half the light from
  around, for most of the sky is out of sight. It takes half a second to change at a door.
- Where the sun casts no shadows, as at the lowest quality, and under the sea, `corner_shade` is 0.

## Consequences

- Room and street differ in brightness by what the camera is in, not by where each thing is.
- No message, save, recording or tile changes.
