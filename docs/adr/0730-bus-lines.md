# 0730: Buses run on lines that the game that uses them names

Date: 2026-12-30. Status: accepted.

## Context

Buses stopped at real stops, but nobody could tell where one went. A bus chose its way at
each corner by chance, had no number, and a player who waited might wait for minutes.

## Decision

- A line is plain data: a number, the names of its two ends and the way it runs. The game gives
  the server a list of them, as it does everything that belongs to a place; `ow-traffic` knows
  which lanes a line runs along and which way.
- A bus that comes out on a street of a line takes that line, keeps to it at every corner, turns
  round at its end, and goes back to it by the shortest of the lanes at hand if works or a closed
  street sent it elsewhere. A bus where no line runs goes on as before.
- The number is on a lit sign at the front and by the door. It is hidden in the paint of the bus,
  in steps too small to see, so that no message changed.
- Stops are named after the streets that cross nearest to them. Prompts say where the bus goes
  and what the next stop is called. Trams say the name of the next station.
- Somebody who waits at a stop of a line has a bus within `traffic.bus_comes_within_s` seconds,
  90 as made. If none is on its way it is sent from out of sight.

## Consequences

- There are no timetables, and buses of one line do not keep apart from each other.
- Changing from one line to another costs a second fare.
- A stop where no two named streets cross within reach is still "the next stop".
