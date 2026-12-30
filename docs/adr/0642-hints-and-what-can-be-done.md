# 0642: One table says what can be done, for a list and for hints

Status: accepted
Date: 2026-12-30

## Context

The controls differ on foot, in a car, in the air and on the water, and only the lessons, which
are scenarios of their own, told them. The plan asks for short prompts on first use of each mode
and for a reference of controls.

## Decision

- `doable.rs` has a table of what can be done at each activity and with which keys. The names
  are those of what the player holds: their own keys, gamepad buttons or buttons on the screen.
- H, or the first line of the menu, lists it. What takes one press can be chosen there, which
  does it. What is held down is only told.
- Whoever has been at something new for a second and a half is told its four most needed
  controls, or as many as fit the screen, once, until they turn to something else. Which were
  told is kept with the settings (`hint_seen`). It waits for other
  news, for a way being followed and for open lists, and there is none in the lessons.
- Hints can be switched off under Controls, Help. Switching them on again brings all back.

## Consequences

- A new activity does not compile without its line in the table; a new control has to be added
  by hand.
