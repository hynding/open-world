# 0029: Your own steps are shown at once

Status: accepted, 2026-12-19.

## Context

The server alone moves players (decision 0027). Across a link with 150 ms
each way, a key press took 0.40 s to show on the presser's own screen:
there, back, and the wait for the next message. Everyone else looked
smooth; your own player felt like wading. The multiplayer plan asks for
client-side prediction with the server in charge.

The usual way is to run the same movement on the client and replay
unanswered controls from each server state. The client cannot do that
here: it has no physics adapter and none of the server's collision
shapes, only the tiles it draws.

## Decision

- **The server says what it has acted on.** `PlayerStatus` carries
  `input_sequence`, the newest controls from that player it had when the
  status was written. Play messages are version 9.
- **The client leads its own player on foot.** `OwnLead` in the runtime
  steps the same character motor, with the realistic rules, over open
  level ground for each set of controls as it is sent, and keeps how far
  each would carry someone. The player is drawn where the server last had
  them plus the steps the server has not yet answered. Because the motor
  is the server's, starting, stopping, walking, running and tiring match.
- **The server stays in charge.** The lead is scaled by trust: the share
  of what the controls asked for over the last half second that the
  server went along with. Against a wall, in deep water or held by
  someone, the server does not move the player, trust falls to nothing
  and the drawn place settles back. At most one second of controls is led
  with, so a dead link does not carry anyone off.
- **Pairs only.** What was answered and where the player was then travel
  in two unreliable messages. They are taken in only as a pair from the
  same tick, so a late or lost one does not make the figure jump. The
  drawn place closes on its target at 20 a second and jumps past 4 m.
- **Swimming too** (2026-12-25). In the water the same motor swims in
  open sea. Only the way over the water is led: how deep a swimmer goes
  is left to the server.
- **Driving too** (2026-12-25). `CarLead` drives a shadow of the player's
  car, the server's own car model on a flat road, under the same
  controls, grip and damage. The car is drawn where the server last had
  it, moved on by what the shadow has done since the newest answered
  controls. Trust would not do for a car, which has a speed to keep: each
  time the server is heard, how fast the real car went and turned is set
  against the shadow over the same controls, and half the difference is
  put right, or all of it past 4 m/s, which means the car has hit
  something. What was drawn is never moved at once but settles, within
  half a second, unless it is more than 12 m out.
- **And everything else a player moves in** (2026-12-25). `CraftLead` does
  for aeroplanes, boats, two-wheelers, the submersible, the jetpack and
  bodies in the air what the server does: all of them move by our own
  arithmetic, with no physics adapter. Each time the server is heard, the
  shadow is put where the server has the craft, its speed is put right as
  a car's is, and the unanswered controls are acted on again. The server
  and the client read the keys with the same functions.
- **Under water, on a wave and on a line** (2026-12-25). A diver's way
  down or up is worked out from where the server has them and how fast it
  has them rising, by the same motor. At the surface only going under is
  led, since only the server knows how the water bobs. A swinger is a
  shadow like any craft: the status now says where the hook holds, from
  the player's feet, and how much line is out (play messages are version
  17). A surfer is left on the wave as the server shows it, and only the
  trimming along it and the turn of the board are led; leading the wave's
  own way would draw the surfer metres in front of it.
- **Only across a network.** A local session is not led.

## Consequences

- `check_together` (150 ms each way, 2% loss): a player's own step shows
  after 0.13 s, which is the motor's own start, down from 0.40 s. A
  walking player is drawn at most 0.43 m from where the server has them at
  that moment, and their figure never moves more than 0.08 m in a frame.
- The first quarter second of walking into something the client cannot
  feel is drawn up to a stride into it before settling back.
- The body turns when the server says so, a third of a second after the
  feet move. Height comes from the server, so on a slope the lead is a
  few centimetres off the ground.
- The client leads by the server's own rules (2026-12-25). The welcome
  carries every rule in force as the text of a rule file, so a server set
  to arcade is led at its pace. Rules a client cannot read are warned of
  and the realistic ones are kept. It also says where players start: a
  new player's camera waits over that place and faces the way the server
  starts them, whatever start the client was given.
- `check_swim_lead`: a stroke shows 0.12 s after the key, down from
  0.42 s.
- `check_drive_lead`: the pedal shows after 0.20 s, down from 0.45 s, and
  most of that is the engine. Through a drive of pulling away, steering,
  braking and backing up at up to 18 m/s, the car is drawn within 0.35 m
  of where the server has it when those controls arrive. Without the lead
  it was up to 5.1 m out.
- A driver who hits a wall sees the car go on into it for as long as the
  news takes, up to a few metres at speed, and then come back.
- `check_craft_lead`: jetpack, motorcycle, boat, aeroplane, freefall and
  parachute are drawn within 0.5 m of where the server has them when those
  controls arrive, and the wingsuit, at some 60 m/s, within 1.2 m.
  Without the lead they were 2 to 19 m out on average.
- `check_body_lead` holds a diver and a swinger to within 2 m of where the
  server has them when the controls arrive, as every craft is, and a
  surfer's trim must show within 0.2 s.
