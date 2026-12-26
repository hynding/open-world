# 0191: Grunion run on their nights

Date: 2026-12-26. Status: accepted.

## Context

The catalogue owes grunion runs (EVT-10). The California grunion spawns on the sand
of this coast from March to August, on the three or four nights after each new and
full moon, for a couple of hours once the tide has turned. The moon (0189) and the
tide (0190) are now both there to go by.

## Decision

- `ow_wildlife::GrunionRules` turns the day of the year, the days since the moon was
  new or full, the hours since high water and the height of the sun into how strong
  the run is. It knows nothing of the sky or the sea themselves.
- The server works those out from its clock, looks once a second, and tells the
  players one number (play messages 39).
- Each player's machine draws the fish. Which squares of sand they come to follows
  from the ground and the level of the sea, and how each one lies from the square's
  number and the clock. So players who stand together see the same fish and none is
  sent, however many there are.
- They come only to ground that rises gently from the water, no more than 420 are
  drawn, and only within 45 m of the eye.

## Consequences

- Nobody can pick them up, and nothing eats them yet.
- To see a run, start in the evening of a date after a full moon: 25 May 2024 at
  23:45 local time has one at Santa Monica.
