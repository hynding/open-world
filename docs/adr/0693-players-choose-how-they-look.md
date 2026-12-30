# 0693: Players choose how they look

Date: 2026-12-30. Status: accepted.

## Context

The plan has players make their own figure from phase 4 on. They could only change the colour of
their shirt, by buying one.

## Decision

- "Your look" in the game menu has all choices but the height, on three pages. Each line goes round
  its kinds, and the change is seen at once by everybody.
- The camera looks at the player from ahead while the page is open, and they go on moving, though
  a world of their own waits meanwhile.
- The choice is kept with the player's other settings on their device, not in the world: it is
  theirs in every world, and no save changes.
- The client asks for it with `GuiseAsk` when it has come in and when it changes. The server grants
  every guise there is; there is nothing in one that helps in play.
- Until they choose, a player looks as their name makes it, always the same. The private number of
  the device is not used: what everybody sees must say nothing of it.
- Paint and what is worn from a shop go over the colour of the top, as before.

## Consequences

- Two players of one name who never chose look the same.
