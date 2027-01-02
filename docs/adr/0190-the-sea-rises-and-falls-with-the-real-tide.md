# 0190: The sea rises and falls with the real tide

Date: 2026-12-26. Status: accepted.

## Context

The sea stood at the zero of the ground's heights at every hour. The catalogue
has owed tides since phase 3 (TER-11). `Ocean` could swing by a set amount with a
fixed period, which nothing used and which is not how this coast behaves: it has two
unequal high waters a day, and the highest of the year reach 1.4 m over the mean.

## Decision

- `ow_ocean::TideRules` gives the level of the sea at any moment as a sum of 15
  steady swings. Their sizes and delays are those the National Ocean Service
  publishes for its gauge on Santa Monica Pier (station 9410840, public domain).
  The king tide of 23 December 2022 comes out within a few minutes and centimetres,
  and a test holds it there.
- The mean is 0.79 m, because the zero of the ground's heights (NAVD 88) lies close
  to low water on this coast and not at the middle of the sea.
- `Ocean` holds a mean level and how far the tide has it over that now. The server
  sets the tide on every tick from the world's clock, so a session with a fast clock
  has fast tides, and one with a fixed hour a still sea. A storm surge raises the
  mean, on top of the tide.
- Players are told the level without the surge (play messages 39), and the viewer
  lifts the water of the terrain tiles to it. Tiles coarser than level 12 keep their
  water where it was: from that far the tide is not seen. Outside play the viewer
  works out the level for the time it shows.
- `tide.enabled`, `tide.scale` and `tide.mean_m` change it.

## Consequences

- The made-up coast of the headless checks turns the tide off, as it does the waves,
  so that depths can be checked to the centimetre. `check_tide` turns it on.
- Low ground that a gate or a bank keeps dry in reality floods if it is under the
  level of the sea. In this region that is the Venice canals and Ballona Creek, which
  have water in them anyway.
- The figures are for one bay. Another region needs its own, or `tide.scale` 0.
- There are no tidal currents yet.
