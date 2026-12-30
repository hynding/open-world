# 0643: The mouse looks around by itself

Status: accepted
Date: 2026-12-30

## Context

To look around a mouse button had to be held, also while running and driving. Browsers give a
page the pointer only after a click, and take it back whenever they like: always for Escape,
of which the page then hears nothing.

## Decision

- The first click in play takes the mouse up, and from then on it looks around. Its first
  button strikes or throws and the second guards.
- Over a list, the map, photo mode and text being typed the pointer is free, and afterwards
  the mouse goes on looking.
- `InputEvent::PointerFreed` says that the device let go of the pointer, and whether the player
  did it. If they did, the menu opens, as it does for Escape elsewhere.
- "The mouse looks around: while a button is held" under Mouse, gamepad and touch screen brings
  back what there was. A finger on the screen works as before.

## Consequences

- An adapter whose device can lose the pointer has to say so. One that cannot need not.
