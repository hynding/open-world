# 2080: A boat adrift comes along on a line

Date: 2027-01-02. Status: accepted.

## Context

A mission said that the player had a boat in tow, and nothing followed them. At sea nobody can get out to tie
a knot as they can with a car.

## Decision

- `tow` after the heading of a boat or a dinghy in a `place` line says that it is to be towed. Whoever plays,
  or a friend, has it on a line as soon as their motorboat comes within 18 m.
- The boat behind is pulled when the line of 9 m is taut and turns its bow along it (`server/boat_tow.rs`). The
  one in front loses what speed it has over 8 m/s. The line goes when its driver gets out.
- `low` in the same place says that a boat has taken in water: it lies deep and askew, and nobody can take it.

## Consequences

The line is no body in the physics and catches on nothing. It is not in a save: whoever goes on with a mission
comes up to the boat again. The check `check_boat_tow` runs on every engine.
