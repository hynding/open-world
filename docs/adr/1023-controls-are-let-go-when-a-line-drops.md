# 1023: Controls are let go when a player's line drops

Date: 2026-12-31. Status: accepted.

## Context

The server acts on the last controls it heard until it hears others. A player whose line dropped
while they walked or drove went on for as long as ten seconds, through whatever was there.

## Decision

When nothing has come from a player across a network for 0.6 s, their controls are let go: no
direction, no sprint, no handbrake or jump. Presses already counted stay counted. The next message
takes over again.

The player is told when nothing has arrived for 2 s, and once when the line has been poor for 3 s.
A client sends its controls at most 62 times a second, however fast its screen is.

## Consequences

Someone running comes to a stand, a car rolls to a stop, and an aeroplane flies on as it was trimmed.
