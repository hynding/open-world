# 0301: The camera comes in front of tents, tall vehicles and stop signs

Date: 2026-12-29. Status: accepted.

## Context

The camera behind the player came in front of walls, and of nothing else. By a market tent its
roof filled the picture, and the back of a stop sign hid the car that was followed.

## Decision

- What the client is shown near the player counts as well: the cloth of tents, and buses, trucks
  and other tall vehicles, each as a box that is turned with it (`earth/clear_view.rs`).
- The plate of a stop sign counts for whoever goes slower than 3 m/s. For those who go faster
  the camera would jump at every corner, and a sign is past in a moment.
- What the player rides in, and what the player's head is inside of, does not count.
- Throws go on meeting walls as before; this is for the camera alone.

## Consequences

- Cars, trees, lamp posts and people can still stand between the camera and the player. They are
  low or thin.
