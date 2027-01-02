# 0194: A phone that calls cabs

Date: 2026-12-26. Status: accepted.

## Context

The catalogue owes an in-world phone (INT-08). The weather to come (SKY-11), the
tides and the moon were worked out and shown to nobody, and the only way across the
map was to walk, drive or fly it.

## Decision

- The phone is one more panel of lines to choose from, as the bag and a shop are, so
  keys, gamepads and fingers all work it. N takes it out, and `PlayerInput` counts
  the presses (play messages 40).
- It has the weather for the next two days, from the model that will bring it; the
  next sunrise, sunset, high and low water and the moon; the last six things the
  player was told; and cabs.
- `PlayConfig::cab_stops` names where cabs go. The application fills it. A ride is
  not driven: a cab comes after a few seconds, and the player is set down on free
  ground near the stop once the ground there has arrived. `ow_economy::CabRules` has
  the fare, which follows Los Angeles' rates.
- A server with only part of the map offers only the stops within it.

## Consequences

- No cab is seen. A cab that is driven there needs routes over tiles that are not
  loaded.
- The clock does not move on during a ride, since others may share it.
- Photos, the map and searching for places keep their own keys.
