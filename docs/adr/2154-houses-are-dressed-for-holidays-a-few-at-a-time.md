# 2154: Houses are dressed for holidays a few at a time

Date: 2027-01-02. Status: accepted.

## Context

Near a holiday the 36 nearest houses and 14 nearest trees are dressed up: strings of bulbs, wreaths,
things on lawns. All of it was one mesh of some hundred thousand corners. Whoever moved 15 m had others
nearest, or the same in another order, and all of it was made again and handed to the graphics card in
one frame.

## Decision

- What is dressed is drawn in groups by the cube of 64 m it stands in. A group is made again only when
  other houses or trees of it are dressed, or when lights go on or off.
- One group is made in a frame, the nearest first, and what there was of it stays until then.

## Consequences

- A few draws more, and a part of them out of sight is passed over.
- Lights along a street come on within a dozen frames, not in one.
