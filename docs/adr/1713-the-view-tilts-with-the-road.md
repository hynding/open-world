# 1713: The view tilts with the road and goes back at speed

Date: 2027-01-01. Status: accepted.

## Context

Behind a car the view looked down by the same angle on the level, up a hill and down one. Uphill it
showed the road surface and downhill the sky. In a climb or a dive an aeroplane hid where it went.

## Decision

- The view looks up and down with the nose: 70% of it on the road and 60% in an aeroplane, at most
  17 degrees. Boats and helicopters do not tilt it, because waves and leaning are not the way ahead.
- Behind a car or a motorbike it is up to 1.8 m farther back at 35 m/s.
- Whoever has the view kept from rising and falling gets neither of the tilts.

## Consequences

- A vehicle that is turned by something else than its course (a tumbling one) moves the view too, as
  slowly as the view follows a turn.
