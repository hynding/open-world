# 0138: People remember, and can be hired

Date: 2026-12-25. Status: accepted.

## Context

People forgot everything the moment they calmed down, and nobody could be asked
along.

## Decision

- Each player has what people think of them, from -1 to 1, by the number a
  person is made from. Harm lowers it. A hand up, an errand done in time and,
  a little, friendly words raise it. It fades, by `regard` rules.
- Someone who thinks badly of a player will not help them in any way. A friend
  pays more for errands and asks less to come along.
- Saves and neighbouring servers are told it. Errands are kept in the same way,
  with who asked for them, and go on where they stopped.
- Someone hired walks the steps the player walked rather than straight at them,
  so they need no path finding and go through the same doors. They get into
  the player's car, and add to what the player can carry. This is `hire` rules.
- Whoever is along steps aside for the player and does not run from trouble,
  but goes home if the player harms them.

## Consequences

- Play messages do not say what people think: the player learns it by talking.
- Whoever is along stays behind when the player goes to another server or flies
  or rides off, and is not kept in a save.
