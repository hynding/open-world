# 0512: Lightning is seen, and its thunder is its own

Date: 2026-12-29. Status: accepted.

## Context

Storms thundered, but nothing was seen: the sound dealt out strokes round each listener, and
no two people heard the same one.

## Decision

- `ow_weather::strikes` deals strokes out by the seconds everyone shares and by squares of the
  map, about as many within sight as the weather says. Whoever asks finds the same ones.
- The client draws each stroke (`earth/bolts.rs`) and lights the sky and everything under it for
  as long as it flickers. The sound of thunder goes by the same strokes, and comes as much later
  as they are far off.
- With calm lights the sky does not flash: the stroke comes and goes once, over a second and a
  half.
- A stroke within 1.5 km of the players may hit a power line, and the power goes out for a while
  (`weather.strike_cuts_power`, 0.08 for each stroke).

## Consequences

- Nobody is hurt by lightning and nothing burns from it.
- Strokes come down to the ground at sea level, so in the hills their feet are hidden.
