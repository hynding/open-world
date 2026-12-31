# 1021: The server sends each player what their line carries

Date: 2026-12-31. Status: accepted.

## Context

Every player was sent up to 64 kB of updates a second. A line that carries less kept the rest
waiting on the way, seconds of it, and speech and answers waited behind it. Two players sharing
200 kbit/s never got as far as being welcomed.

## Decision

A client says five times a second what it has heard (`LineReport`): the newest tick, how long ago
that came, and how many updates in all. From that the server keeps a `LinePace` for each player.
While answers come later than at their best, it measures what the line carries and sends less than
that; while they do not, it sends more. Losses alone slow it down only when they are many. Below a
fifth of the most, updates and statuses go half as often. When no report comes, less and less is sent.
Whoever has just come is sent the least until they answer, so that the welcome comes first.

An update is cut into pieces no larger than the transport carries whole
(`NetCapabilities::whole_bytes`), so that one lost packet does not lose all of it.

`LinkQuality` in `ow-null` can now stand for uneven, slow and stalling lines too, and
`NetHub::hold` for one that drops for a while.

## Consequences

This works the same over every transport, as nothing is asked of it. Server messages are version 19.
A player needs about 100 to 130 kbit/s to the game and 100 kbit/s back while speaking; under that
speech has holes.
