# 0081: Players ride the trains of landmarks

Date: 2026-12-25. Status: accepted.

## Context

A roller coaster's train already runs by the shared play time (0080), but
nobody could get on. The big wheel stops a car for whoever asks (0039). A
coaster keeps its own times, so its riders wait for it instead.

## Decision

- A `Train` says where in a car its riders' feet are and where beside a car
  they get on and off. One with no seats takes nobody.
- `TrainRun` in `ow-assembly` holds the one thing that is not a matter of time
  alone: with the power out, a train comes in and stays. The viewer and the
  server both use it.
- The server only keeps who sits where. The use key beside a train standing in
  the station takes the nearest free seat. Aboard, it asks to get off, which
  happens at once in the station and otherwise when the train is back.
- A new activity, `OnTrain`, takes play messages to version 20.
- A rider faces the way the train goes, and the camera turns with it. A
  player's own view is drawn at the time the train is, so they stay together.
- The rules are `train.enabled` and `train.reach_m`.

## Consequences

- `check_train` rides a small coaster on every physics adapter: on, over the
  top, off at the platform, a power cut on the way, and trains switched off.
- Riders stand upright, as on the wheel and the bus: there is no sitting body
  yet, and they do not lean with the track.
- A player who joins in the lap after a power cut may see the train run until
  it is next in, while the server still holds it.
- Townspeople do not ride.
