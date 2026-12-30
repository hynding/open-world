# 0802: Vehicles wait in yards that the game names

Date: 2026-12-30. Status: accepted.

## Context

Dirt bikes belong by a trail and golf carts by a course, not beside every player. Horses wait at
stables, and that worked.

## Decision

- The game gives the server a list of yards: a name, what waits there, where the row stands and
  which way it faces, and how many there are.
- What waits is put out when somebody comes within 250 m, and taken back once everybody is 350 m
  away from it and nobody is on it.
- Kayaks lie on the first water ahead of their yard that is deep enough, so they follow the tide.
- What came from a yard is nobody's: it is not saved, and taking it is no theft.
- Somebody in a golf cart is in the open: they are drawn on its bench, and so is whoever is
  along.

## Consequences

- A golf cart left in the street is gone when everybody has been away from it.
- Stables stay as they are, since horses have more to them.
