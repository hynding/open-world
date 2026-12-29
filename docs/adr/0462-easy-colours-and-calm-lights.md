# 0462: Colours that nobody confuses, and lights that do not flash

Date: 2026-12-29. Status: accepted.

## Context

Marks on the small map were told apart by colour alone, some of them by red and green. About
one man in twelve cannot tell those two well. Beacons and fireworks flash, which can bring on
a seizure or a migraine.

## Decision

- **"Colours easy to tell apart" changes the colours of the map's marks and of the guides
  drawn in the world.** They were chosen by how they look with each of the three kinds of
  colour blindness: the closest two are at least 24 apart in CIELAB, where the usual ones come
  within 16. A test works that out.
- **"No flashing lights" has a beacon always lit, its two halves changing places slowly,
  and draws an explosion without its glare. Fireworks are not drawn**; they are still heard.
- Both are off until asked for. An application may ask for them at the start where the
  player's computer says so.

## Consequences

- The blinkers of cars and the strobes of airliners still blink: they are small, and slower
  than three times a second.
- Thunder is heard and lightning is not drawn. If it ever is, it has to look at this setting.
