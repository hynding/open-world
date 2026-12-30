# 0542: A device that is behind draws fewer dots

Status: accepted
Date: 2026-12-29

## Context

When frames took too long, only far detail and then the sun's shadows were cut. Most of what a
frame costs a graphics card goes by the number of dots, which on a laptop with a fine screen is two
to four times that of the screens the tiers were chosen for. The plan asks that the size drawn at
does not follow the window.

## Decision

- The render port has `set_sharpness`: the share of the window's dots along each side that the
  scene is drawn with, from 0.4 to 1. The result is enlarged. The interface keeps every dot.
- Each tier draws at most so many dots: 1.6 million on low, 2.6 on medium, 3.7 on high (2560 by
  1440) and 8.3 on ultra (3840 by 2160).
- While the device is behind, the share falls in steps of a tenth to 0.6. It starts after far detail
  has been cut by 1.4 times and is at its least before the shadows go. It comes back the same way.
- A picture taken in photo mode has every dot.

## Consequences

- The governor does not know whether the processor or the graphics card is what is slow. Where it is
  the processor, the picture gets softer for nothing.
- A share of 1 costs nothing: the scene goes to the window as before.
