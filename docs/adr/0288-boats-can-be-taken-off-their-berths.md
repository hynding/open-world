# 0288: Open boats can be taken off their berths

Date: 2026-12-28. Status: accepted.

## Context

The harbour has several hundred moored boats, which are part of its tiles (0283) and could not
be used. The one boat a player could steer was moored off the coast where they started. Sending
every moored boat as a vehicle of its own would cost each player near the harbour a great deal
for boats that nobody takes.

## Decision

- An open motorboat lies on each berth under 10 m whose boat has a motor. It is the boat that
  players steer, drawn from one place (`ow_built::open_boat`), so nothing changes when it is
  taken.
- It stays part of the tile until somebody presses the key beside it. Then its number is
  recorded as down in the damage book, as a street light's is, which every player already gets,
  and a boat to steer is put in its place.
- A boat that nobody steers goes back when every player is `boat.returns_m` (400 m) from it and
  from its berth.

## Consequences

- No message and no save changed, and nothing is sent about a harbour nobody takes boats from.
- A berth is still empty after a saved game is loaded, until the player has gone away once.
- Yachts and boats with a cabin cannot be taken.
- The sides of every moored hull were drawn to be seen from inside only. They face out now.
