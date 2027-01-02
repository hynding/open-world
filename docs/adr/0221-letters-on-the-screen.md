# 0221: Letters on the screen

Date: 2026-12-26. Status: accepted.

## Context

Looking for a place by its name, and saying something to others in a session, needed a
keyboard. Someone with a gamepad or a touch screen could do neither, though the controls
plan promises that everything can be done with each.

## Decision

- While something is spelled out and the last thing used was a gamepad or a touch screen,
  letters stand at the bottom of the screen. A finger types the one it lands on. The
  directional pad or the left stick moves a mark, and A types what it is at.
- What is typed comes out as keys of a keyboard, so the rest of the client reads one kind
  of typing. X, Y, B, Select and Start are delete, space, close, the switch between
  finding and saying, and done.
- Either is begun from the settings, which both devices can already open, and a touch
  screen has a button for finding as well. No button of a gamepad was free for it.
- Someone at a keyboard who takes up a gamepad halfway has the letters shown by the first
  press, which types nothing.
- The buttons along the top of a touch screen take a second row where the screen is too
  narrow for them. The last of them was off the edge of a phone held upright.

## Consequences

- The Tab key switches between finding and saying on a keyboard too.
- The letters are those the search and the chat know: small ones, digits and a few marks.
- The keyboard of a phone itself is not asked for.
