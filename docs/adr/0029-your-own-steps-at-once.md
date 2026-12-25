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
- **Only on foot, only across a network.** In a vehicle, in the air or in
  the water the player is drawn as before. A local session is not led.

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
- Vehicles, flight and swimming are not led. Driving at 150 ms each way
  still answers late.
