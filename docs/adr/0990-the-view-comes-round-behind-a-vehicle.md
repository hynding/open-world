# 0990: The view comes round behind a vehicle

Date: 2026-12-31. Status: accepted.

## Context

Somebody who got into a car kept looking the way they had looked on foot, even at the front of
the car, and had to steer the view by hand through every bend. In a small shop the camera stood
right behind the player's head, which hid whoever was behind the counter.

## Decision

- `play/chase.rs` turns the view behind any vehicle when the player gets in, and keeps it there
  from 1.5 m/s on. For 2 s after the player turned the view themselves, or while they hold it
  with the pointer, it is left alone. From the seat it turns with the vehicle.
- It is the client's alone. No message or recording says anything new, and what the player
  sends (their heading) is the view's, as before.
- A wall that brings the camera within 2 m of a player on foot moves it over their shoulder, and
  back from 2.8 m on.
- An open list or menu has no names of places written across it, in the world view too.

## Consequences

- Whoever gets out of a vehicle walks the way it faced, not the way they looked before.
- The camera has one more thing that moves it. A new way of getting about has to say its heading
  and speed to `PlayControls::chase` if it should be followed.
