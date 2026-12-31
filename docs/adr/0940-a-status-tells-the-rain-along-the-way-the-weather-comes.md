# 0940: A player's status tells the rain along the way the weather comes

Date: 2026-12-30. Status: accepted. Follows 0510 and replaces 0348.

## Context

Weather already comes in from the sea at 11 m/s, but a client only knew the weather where
its player stands. Rain began on the player's head without having been seen, and lightning
was as frequent far off as here. Record 0348 told the rain at six places and hung a curtain at
each. A front then went from one to the next, and nothing was seen of it within 9 km.

## Decision

- **A status holds a `Horizon`**: rain and lightning at 15 places 5 km apart, up to 35 km
  before and behind the player on the line that weather comes along. Weather is the same
  everywhere on a line across it, so this tells the whole land within sight.
- **It takes one byte while all of it is dry** and 35 while it is not. The server works it
  out once a second for each player.
- **The client hangs what is told in the sky**: curtains of rain under a dark bank of cloud
  where it rains harder than here, before which the far part of the cloud layer gives way, and a bank of fog off the shore where low cloud lies on the sea. They are one
  ring of eight parts, made again when the eye has moved 300 m or 12 seconds of the
  world's time have passed. Rain slants down across it, as it did in 0348.
- **Lightning strikes by how often it does at the place it strikes**, so that a storm
  flashes and rumbles before it arrives.
- **Rain begins within 0.4 hours and ends within 0.8**, not 1.5 as the rest of the weather
  changes. A front with an edge of 60 km cannot be seen coming.

## Consequences

- Play messages change (version 99), and so does the file of a kept moment (its version 3;
  those before it are still read, with a dry horizon).
- Recordings made before play back with rain that begins and ends at other times.
- Whatever draws or sounds weather far off asks `Weather::lightning_at` and
  `Horizon::rain_mm_h`, not the weather here.

## Left out

Fronts that lean or bend, and clouds with towers. Weather that is held by a rule or an
option is the same everywhere, so none of it is seen coming.
