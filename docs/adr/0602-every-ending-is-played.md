# 0602: An automatic player goes to every ending of a mission

Date: 2026-12-30. Status: accepted. Follows 0600; extends 0111.

## Context

Reading a mission shows that every ending can be come to on paper. It does not
show that the ground, the streets and the people let a player get there.

## Decision

- `attempt_mission` has the automatic player of the challenges go the shortest
  way to an ending that is asked for by name. It walks up to people, gives the
  answer that leads on, follows at a distance, takes people along on foot or in
  a car, and picks things up.
- Where a mission gives the player something it later asks for, the shortest
  way is one on which it was given.
- It says when it came to each step, and leaves a recording.

## Consequences

- A mission can be checked in seconds on the real map, in each of its endings.
- The player knows nothing of walls and drives badly in thick traffic, so places
  are best in a line of sight or along one street.
