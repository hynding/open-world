# 1160: Each device is held its own way, and so can each gamepad be

Date: 2026-12-31. Status: accepted. Builds on 0460.

## Context

The controls plan asks for dead zones, response curves and inversion, by device and by way of
going about, and for saved profiles. There was one dead zone for both sticks and one fixed
curve for looking around. How fast the view turns and whether up is down held for the mouse, the
gamepad and the touch screen at once, though somebody who flies with a stick seldom wants the
mouse upside down. A second gamepad with a worn stick had to share the first one's settings.

## Decision

- **A mouse, a touch screen and gamepads each have a page and settings of their own**: how fast
  the view turns, whether up is down, and what only they have. Old settings files are read as
  before: the one value they hold is taken for every device.
- **How a gamepad is held is one value, `PadProfile`**: its buttons, its shaking, and how its
  sticks and triggers answer. One holds for every gamepad. Any make can be given one of its own,
  which begins as a copy, and it is known again by its make. At most 16 makes have one.
- **Each stick has its own rest, and both a place from which they count as all the way over**,
  for worn ones that no longer reach their rim. While these are set the page shows how far from
  the middle the sticks are, so that a player sees where theirs come to rest.
- **A curve is one of four**: even, or finer near the middle by three degrees. There is one for
  walking, one for driving, one for flying and one for turning the view. As they come they are
  what they were: even, and squared for the view.
- On foot a curve bends how far the stick is pushed and never where to. For the view, and for
  wheels, each way is bent by itself.
- **The platform says which devices are there** (`DeviceCame`), so that the very first press of a
  gamepad is read as its owner set it.

## Consequences

- Two gamepads of one make share their settings; no platform tells them apart reliably.
- A browser gives a gamepad's name and not always its make, and only after a button of it was
  pressed. The same gamepad may count as another make in a browser and on the desktop, whose
  settings are kept apart anyway.
- The page "Mouse, gamepad and touch screen" is gone; its lines are on the three new ones.
- It has been tried with made-up gamepads only.
