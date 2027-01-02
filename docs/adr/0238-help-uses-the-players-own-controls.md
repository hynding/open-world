# 0238: Help with driving and climbing uses the player's own controls

Date: 2026-12-27. Status: accepted.

## Context

The plan for controls asks for assists: a car that is easier to keep on the road, brakes
that come in time, and climbing without a key (UIX-02). The server decides what happens and
the client foresees it from the controls it sends.

## Decision

- Help is given in the client, before the controls are sent. It changes the same
  `PlayerInput` that keys and sticks make, so the server and the foresight of the client
  need to know nothing of it, and nobody can do with it what they could not do by hand.
- While the player does not steer, the car follows the lane it is in, along the way that is
  shown to a place that was searched for, or else straight on. It brakes before bends, before
  the end of a road and before whoever is in the lane. The player still chooses the speed,
  and steering takes over at once.
- Whoever walks against something and gets nowhere has the jump control pressed for them.
- Both are off at first and are kept with the settings.

## Consequences

- It sees only the roads and the figures the client has loaded.
- It stops at red lights, which it knows by the lamp the figure shows. At a stop sign it
  stands a second and then lets the player go on: who may go first is for them to see.
