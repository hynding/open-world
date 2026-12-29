# 0502: A cab takes a player to a friend

Date: 2026-12-29. Status: accepted. Builds on 0501 and 0194.

## Context

Friends on one server can be kilometres apart. Jumping to one at a press would undo
distance, which much of the game is about.

## Decision

- **It is a cab like the others**: it takes its time to come, costs its fare, needs a
  signal and somebody who stands on their own two feet, and goes only to a member who
  does not hide.
- **It stops where the friend last stood on dry ground**, so that nobody is set down in
  the sea or in the air beside a paraglider.
- **Whoever comes with an invitation starts at that same place** and pays nothing.

## Consequences

- On a server where cabs are switched off friends have to go the way themselves. The
  guide along the roads leads to a friend and follows them as they move.
