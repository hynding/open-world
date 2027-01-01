# 1631: A step of a job takes a page a few milliseconds

Date: 2027-01-01. Status: accepted. Adds to 0430.

## Context

A page in a browser does jobs between two frames and cannot stop a step halfway. The longest frames
while driving, flying and walking into shops held single steps of 7 to 30 ms.

## Decision

- The buildings of a tile are made in eight parts and not four.
- What is looked up of a built tile to play on it is one thing in each step, and what is known of
  its streets is found in a step of its own before what goes by it.
- Things along streets that are drawn with all there is to them are added six at a time, and the
  goods of a shop a stand at a time.
- Where helpers run errands apart, they make the shapes of landmarks as they make those of tiles.
  A shape that does not come back is made where it is needed.

Steps are still counted and never timed, and what they make is the same to the last number.

## Consequences

- There are more steps, so a page that is told to begin no step late in a turn leaves more time to
  the frame.
- Something new that goes through a whole tile belongs in a step of its own.
- The sine of a place on the map of the whole Earth is taken with `ow_math::sin_of_turns`: a large
  angle costs a browser some ten times as much as a small one.
