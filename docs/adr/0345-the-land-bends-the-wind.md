# 0345. The land bends the wind

Date: 2026-12-30. Status: accepted.

## Context

The wind was the same at the foot of the bluffs, on their edge and behind a
tower. Whoever flew a parachute, a wingsuit or an aeroplane along the coast
got nothing from the slope that real pilots there soar on.

## Decision

- `ow_weather::LandWind` says what the land at one place does to the wind:
  how much the air rises or sinks with the slope, how much faster it is over
  a crest or slower in a hollow, and how much a building up the wind keeps
  off. It is a pure function of the wind, the heights of the ground 40 m and
  120 m up and down the wind, and the buildings within 60 m up the wind.
- It is part of a player's `Weather`, and `wind_at_height_m_s` and
  `updraft_m_s` apply it, so whatever reads a player's wind has it, and the
  client guesses ahead with the same numbers the server uses.
- The numbers of the weather itself stay those over open land, which is what
  the display and the townspeople speak of.
- Each effect fades with height: a slope's over some 90 m, a crest's over
  50 m, a building's at its roof.
- The land round a player is looked at four times a second, and the wind goes
  to what it finds within about a second.
- The rule `weather.land_wind` multiplies all of it; 0 turns it off.

## Consequences

- A steady sea breeze over the Palisades bluffs carries a parachute.
- The lee of a hill sinks less than its front rises, as air comes loose there.
- What nobody rides, such as a drifting ball, has the wind over open land.
- There are no eddies and no thermals. The message of a player's status is
  one version on (94).
