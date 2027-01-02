# 1891: What is costly to ask is asked last

Date: 2027-01-02. Status: accepted.

## Context

Since the town has three times the trees and many more people, several things on a client were
asked of everything near, every frame, and then thrown away: whether a wall hides a name for
which there is no room on the screen, what is built on a square of beach where nobody can lie,
how a boat lies on swell that is too far off to be seen.

## Decision

- `place_labels` takes a function that says whether a name can be seen, and asks it only for those
  there is room for, in their order. What is shown is the same.
- A look along a line passes over houses beside it by a box around them before it looks at walls.
- What is built on a square of beach is gathered when the first dry place asks for it.
- A route of boats is passed over when its boat is farther than any can be seen.

## Consequences

- Flying low over the town costs a desktop a quarter less than before.
- Code that picks some of many things takes the costly question as a function, and asks the cheap
  ones first.
