# 1473: The report of a stop stays on the player's computer, and they choose what becomes of it

Status: accepted.

## Context

When the game stops by itself, what it had to say is gone with its window. Sending reports needs a
host and a promise about what is in them, and waits for the owner of the project.

## Decision

- **`DevicePort`** tells how the device is doing and takes a note of what the game does, every ten
  seconds. What goes with a stop is made by the adapter, which alone can notice one.
- **The report is a text under `last-stop.txt`** in a store the client is given. At the next start
  the player is told once, and the menu has a line for it until they keep it in a file or throw it
  away. Nothing sends it anywhere.
- **The note has no name in it:** the machine, memory, battery, what the player was doing, the hour
  and the place in the world.

## Consequences

- A report nobody looks at is replaced by the next one.
- Sending one would be another line in the same menu, and a port of its own.
