# 1231: A screen has a button for every letter a prompt asks for

Date: 2026-12-31. Status: accepted. Builds on 0460 and 1160.

## Context

Prompts name keys, and are said again with the names of the buttons in use. Where a phone had
no button for a key, the letter was left in the prompt and nothing could be done about it: a
cab's "Q to be there at once", and the bucket under a helicopter. In a game at the pier the
hint offered "1 to 9 for a hole", and stood in five lines over the holes themselves.

## Decision

- **A letter that a prompt asks for and that has no button gets the button for what is
  offered**, with the letter on it, for as long as the prompt stands. New prompts need nothing
  more than to say "Press Q to ..." or "..., Q to ...".
- **A row of digit keys is offered only to a player who has one**: ", or 1 to 9 ..." is left
  out for a gamepad and a touch screen.
- **On a low screen short sentences of a prompt share a line** of up to 44 characters. On a
  larger one each still has its own.
- **While a throw or a swing is being timed, its bar is what a player is told**, before any
  news. The news came over the bar just as it had to be watched.

## Consequences

- Only one such letter fits at a time; a prompt with two of them shows the first.
- A letter on a button says less than a word. Whatever is used often should still be given a
  button with a name.
