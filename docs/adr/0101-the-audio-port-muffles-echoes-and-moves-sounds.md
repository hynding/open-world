# 0101: The audio port muffles, echoes and moves sounds

Date: 2026-12-25. Status: accepted.

## Context

The port could place a sound, make it louder and change its pitch. A car behind
a house sounded like one in the open, only quieter, and one that went by kept
its pitch.

## Decision

- `PlayDesc` gains `clear_below_hz`, the pitch above which nothing is left, and
  `echo`, how much of the sound comes back from around. Both are neutral unless
  said.
- `AudioPort::set_space` says what an echo is like where the player is: how
  long it lasts and how dull it is. There is one such space at a time.
- The velocities the port already took are for the change of pitch as things
  pass. An adapter that does not do this ignores them.
- The runtime works out walls, distance and delay, and tells the port the
  result. The port knows nothing of buildings.

## Consequences

- The null adapter takes all of it and does nothing. The conformance checks
  change one voice from clear to muffled and back.
- Sound goes through a wall, never round it. Sound that bends round corners,
  or comes in by a door, would be worked out in the runtime with the same port.
- There is no filtering for headphones that tells front from back.
