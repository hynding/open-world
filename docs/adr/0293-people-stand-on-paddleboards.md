# 0293: People stand on paddleboards

Date: 2026-12-28. Status: accepted.

## Context

On a calm morning the water off Santa Monica has people on paddleboards. There were surfers,
dinghies, jet skis and boats, and nothing that goes by somebody's own arms.

## Decision

- `ow_vehicles::Paddleboard` is a `Boat` hull of 92 kg with whoever stands on it. It is pushed
  in strokes: the blade is in the water for a little over half of each, so the board surges
  and glides at about a walk, 1.7 m/s. Wide strokes on one side turn it, on the spot as well,
  for it has no rudder. Its numbers are the rule set `paddleboard`.
- One is moored to port of the motor boat, past the jet ski. Scenarios can put one out as
  `paddleboard`. It has no tank and takes nobody along.
- Whoever is on one does `PlayerActivity::Paddling`, and is drawn as `StandIn::Paddling`: a
  person with a paddle in both hands. The paddle is hung between the two hands of the pose, so
  it goes where the arms go. A client makes the strokes itself, one for every 2.15 m the
  board goes or 0.9 radians it turns, as it does with steps.
- Others are out as well. `SeaRoute::sort` says what goes along a way over the sea: boats that
  sail, boats with motors, or people on paddleboards, who go home in more than a breeze. As
  with the boats nothing of them is sent. Those near are drawn with one of 14 pictures of a
  stroke, so all of them share a few meshes.
- Play messages are version 60 for the new activity and stand-ins, and messages between
  servers are version 11 for the new kind of ride. Older saves load.

## Consequences

- `check_paddleboard` swims out to one, turns it, paddles it and steps off.
- Nobody falls off one, and there is no board without a paddle.
- Waves lift a board as they do a boat, and one is not surfed on.
