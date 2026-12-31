# 1022: Speech is held as long as its frames are late, and said twice to those who lose some

Date: 2026-12-31. Status: accepted.

## Context

Four frames of speech, 80 ms, were held before the first was played, whatever the line was like. Over
bad wireless a third of what was said came too late or not at all.

## Decision

A listener measures how unevenly each speaker's frames come (`Arrivals`) and holds so many that
nearly all are in time, from 4 to 25 frames. When more are held for a second than are needed, one is left
out, so that nobody is heard later than they need be.

Each frame carries the one two before it once more. The server takes that out again for listeners
whose line loses nothing or has no room, by their `LinePace`.

## Consequences

93 to 99.6% of what is said over the lines of `check_poor_lines` is heard as it was said, where it was
55 to 97%. A speaker sends 24 kbit/s more. Over a stream (WebSocket) speech still has gaps when packets
are lost, as all that follows a lost one waits for it.
