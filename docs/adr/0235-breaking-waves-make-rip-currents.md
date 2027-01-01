# 0235: Breaking waves make currents along and out from the beach

Date: 2026-12-27. Status: accepted. 1280 has them go by the tide, 1282 shows them.

## Context

The feature list asks for longshore and rip currents. The water only ran with a storm
surge or a tsunami, so a swimmer off an ordinary beach was carried nowhere.

## Decision

- `ow_ocean::RipRules` says how the water runs at a distance along the shore, a depth and a
  height of the waves: slowly along the shore, and out to sea in a rip some 22 m wide.
- The beach is divided into stretches of 380 m, and 70% of them have one rip. Which, and
  where, comes from the number of the stretch, so it is the same for everyone and always.
- A rip runs 1.1 m/s for each metre of wave height, 1.8 m/s at most, and swells and
  slackens. It dies away where the sea is 5 m deep, past the breakers.
- It is added to the current of the surge, so swimmers and boats feel it as they did that.
- A swimmer in one is told to swim along the shore, which is the real advice.

## Consequences

- `check_rip` covers it headless on every physics engine.
- It is not drawn, and the townspeople who swim and the lifeguards do not feel it.
- The client's own guess of where its swimmer goes does not know it: the server's word
  puts it right, as with the surge.
