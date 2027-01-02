# 1161: A phone steers by being tilted

Date: 2026-12-31. Status: accepted.

## Context

The controls plan has tilt for cars, boats, aeroplanes, the parachute and the wingsuit on a
touch screen. Browsers give angles about the device, which jump when it is held upright and say
nothing of how its picture is turned.

## Decision

- **The platform port tells which way is up, in the axes of the screen as it is seen**
  (`Tilted`). That is steady in every position, and no angle of any library crosses the port. It
  is told only after `watch_tilt`, and `TiltRefused` says once that it will not be.
- **To the sides it is measured from the level of the world.** Straight ahead is always the
  same and nobody has to set it, whether the phone stands or lies flat.
- **To and fro it is measured from how the phone lay as the steering began**, because some sit
  and some lie. Opening and closing a list begins it anew. The upper side toward the player is a
  stick that is pulled: the nose goes up.
- Within 2 degrees it is level. All the way over is at 30, which can be set from 15 to 50, and
  it has a curve like a stick. The steering follows with a time constant of 0.06 s, which takes
  the trembling out.
- **It is off until the player turns it on**, for roads and water or for the air as well. On
  foot, in a helicopter, under water and in the cab of a train it does nothing: there a stick has more to say, or the rails do.
- A thumb on the stick has the last word, and so has any other device that is taken up.
- The settings offer it only where the device may feel it. When it is refused it is turned off,
  and the player is told.

## Consequences

- Nothing changes in the play messages: it comes out as the steering a stick gives.
- On the desktop it can only be scripted (`tilt=20,45`).
- It was never tried with a real phone in the hand. How far to tilt, and which way feels like up
  in an aeroplane, are guesses until then.
- A phone that turns its picture round while it is steered starts from the new side at once, but
  the picture jumps. The player can lock that in the phone's own settings.
