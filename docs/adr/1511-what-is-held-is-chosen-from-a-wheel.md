# 1511: What is held is chosen from a wheel

Status: accepted
Date: 2027-01-01

## Context

Held things were gone through one by one, or picked in the bag three pages in.

## Decision

- **Tab** opens a wheel of up to eight held things and empty hands. On a gamepad the button for the
  next held thing opens it when it is held down, and a stick points at one. Touch has a button, and a tap on
  a thing takes it. The mouse points, and a number takes the thing with that number.
- The wheel is a **list of the server's** like any other, under a heading the client knows. So
  reading aloud, pages of more than eight, phrase books and replays work without more code, and the
  client only draws it round.
- The time goes on while it is open.

## Consequences

- `Tab` started a guided tour while playing; it does so now only from the globe and the map.
- `PlayerInput.wheel_presses` is part of play messages 126.
