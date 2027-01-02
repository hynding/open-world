# 0236: A camera beside the way films vehicles

Date: 2026-12-27. Status: accepted.

## Context

The feature list asks for a cinematic camera beside the first and the third person.

## Decision

- The camera key goes on from the view of the eyes to `CameraKind::Film` in a vehicle, and
  from there behind it again. On foot it goes between the two others, as before.
- It is a camera that stands still ahead of the vehicle and beside its way, turns with it,
  and moves on when it has gone by, when something stands between, or after 9 seconds.
- Where it stands comes from the ground and the walls the client has loaded. Where there is
  nowhere to stand the camera is behind the vehicle.
- It changes nothing of how the vehicle is driven, and the server does not know of it.

## Consequences

- An aeroplane, which is steered by where the camera looks, keeps the heading the player
  last gave it, and can still be turned.
