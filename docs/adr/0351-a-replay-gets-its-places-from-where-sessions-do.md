# 0351. A replay gets its places from where sessions do

Date: 2026-12-31. Status: accepted.

## Context

A recording does not hold the places of its world. Whoever played one back passed in big wheels, courts, landmarks and missions, but not the bus lines, hospitals, stables and other places that came later. Buses then ran in the session and not in the replay, and the two drifted apart in the streets.

## Decision

`PlayServer::replaying` takes a function that puts the places into the settings, in place of a list of some of them. The application uses that one function for sessions and for replays.

## Consequences

A new kind of place reaches replays without anybody thinking of it. Recordings themselves do not change. One made with other places than today's still drifts, and says so.
