# 0321: Players go windsurfing

Date: 2026-12-29. Status: accepted.

## Context

Windsurfers cross the bay in the afternoon breeze, and a player could only watch them. A player
could sail a dinghy and stand on a paddleboard, so both halves of a windsurfing board were there.

## Decision

- `ow_vehicles::Windsurfer` is a `Dinghy` with the numbers of a board, a fin for a centreboard
  and a sailor who hangs from the sail for the crew. What the water holds against it falls away
  as it climbs over its own bow wave, about half at 2.8 m/s. So it ploughs at about half the
  speed of a light wind and skims at about the speed of a breeze over 5 m/s. Its numbers are the
  rule set `windsurfer`.
- One is moored to port of the motor boat, past the paddleboard. Scenarios can put one out as
  `windsurfer`. It has no tank and takes nobody along.
- While nobody is on it, its sail lies on the water (`StandIn::WindBoard`). With somebody on it
  the sail is up (`StandIn::WindBoardSailed`), and each client turns the sail to the wind, as it
  does that of a dinghy. Whoever sails it (`StandIn::Windsurfing`) stands on the side the wind
  comes from, faces the sail and leans back from it. The sail and the pose are those of the
  windsurfers who go by.
- Play messages are version 67 for the new activity and stand-ins, and messages between servers
  are version 12 for the new kind of ride. Older saves load.

## Consequences

- `check_windsurfer` swims out to one, sails it across the wind, lets go of the sail and gets
  off.
- Nobody falls in, the sail goes up at once, and there are no jumps off the waves.
