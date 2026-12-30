# 0731: Drivers park at the kerb, and people drive off from it

Date: 2026-12-30. Status: accepted.

## Context

Cars at the kerb were put there and never moved, and cars in traffic never stopped anywhere.
A street with houses had no comings and goings.

## Decision

- Some of the drivers who come into a residential street, `traffic.parks_share` of them, take a
  free place at its kerb ahead. They signal, stop beside the car before it, back in, get out,
  walk round the car and on along the street.
- Every `traffic.sets_off_every_s` seconds or so somebody who walks by a parked car goes and gets
  in, waits for the road behind to be clear and pulls out.
- Those behind leave room for a car that is to back in. A driver who has nobody's room for nine
  seconds gives the place up and drives on, also one who is half in.
- The car is one thing all the while. It is handed from the traffic to the kerb and back with its
  body and its picture, so that nothing blinks. A place somebody has left is free again.
- The back wheels follow the way in and the front swings, so that a car clears those before and
  behind it. A test holds that.
- Only ordinary cars, whole, on streets with one lane each way, and only where a player is near
  enough to see it.

## Consequences

- Places of a tile are now also worked out for one street at a time.
- Nobody parks in a car park, a driveway or a red kerb, and nobody looks for a place twice.
- What a player's own car stands in the way of waits for it, as in any street.
