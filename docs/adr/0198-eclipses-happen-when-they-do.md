# 0198: Eclipses happen when they do

Date: 2026-12-26. Status: accepted.

## Context

The plan for the sky asks for eclipses when they occur. The moon was placed to a third
of a degree, more than half its own width, so it passed the sun by when it should not.

## Decision

- `ow-sky` places the moon with the 34 and 27 largest terms of Meeus's chapter 47, good
  to about a hundredth of a degree, and gives the sun a distance. Dallas goes dark on 8
  April 2024 within half a minute of the times that were measured there.
- `sun_covered` is the share of the sun's disc behind the moon for an eye anywhere, and
  `earth_shade` how dark the shadow of the Earth is at a point beyond it.
- `SkyLight` takes the sun and the sky down with the share that is covered. An eye
  hardly notes a partial eclipse, so the colours of the sky go only as the last of the
  sun does. In totality the stars and the sun's corona come out.
- The moon in the Earth's shadow is copper red and gives no light.
- The phone tells of an eclipse within the day ahead, and all are told as one begins.

## Consequences

- The tides and the runs of the grunion follow the better moon.
- Street lamps, animals and people take no note of a total eclipse yet.
