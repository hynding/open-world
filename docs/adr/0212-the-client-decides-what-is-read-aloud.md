# 0212: The client decides what is read aloud, and a port says it

Date: 2026-12-26. Status: accepted.

## Context

The accessibility plan asks for menus that are read aloud. Everything in the game is
chosen from numbered lists and offered in short lines, so a player who cannot see the
screen well can go a long way by ear, if the right words are said at the right time.
Every system has its own voices, which such players have already set up.

## Decision

- `NarratorPort`, beside the microphone in `ow-port-voice`, says one text at a time in
  place of the last, tells whether it is still speaking, and stops. It takes any text as
  words to say: names and talk of other players are read too.
- `Narrator` in the runtime decides what is said. A list is read whole when it opens;
  after that only the line that was changed, or that a gamepad moved to. Lists go before
  anything else that is being read. What the player is offered is read once it has stayed
  for a moment, and not again as they step in and out of reach. What there is to do, what
  the host says and what players write are read in turn.
- A number that changes in an open list is read only after a key was pressed, so that a
  clock or a running price does not talk without end.
- It is off at first. Settings, line 6, turns it on and sets the speed, and an app can
  start with it on.

## Consequences

- Measures are read in the player's own units, as they are shown.
- Things in the world are not described: where a car is, or a kerb, has to be heard from
  the world's own sound. The search and the way to what it finds are not read yet.
- Someone who also has a screen reader on hears only this, as the game draws its own text.
