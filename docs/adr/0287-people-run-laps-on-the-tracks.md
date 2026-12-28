# 0287: People run laps on the tracks, and players are timed there

Date: 2026-12-28. Status: accepted.

## Context

Running tracks are in the tiles (0285) and nobody was on them. Tennis courts and baskets have
people at them, whom a player joins with a key. A lap needs no partner and no key.

## Decision

- `ow_games::LapRules` says who runs on a track for two hours at a time, by day and while it is
  dry: up to six people, each with a pace of their own, the slower ones in the outer lanes.
- Where each is follows from the time everybody shares, so the server keeps nothing of them
  but who there is. At most two tracks near players have runners at once.
- A player who crosses the finishing line on foot is timed from it. When they come back to it
  after a whole lap they are told their time and their best there since they came.

## Consequences

- The runners give way to nobody and are not solid, as the people on the courts are not.
- Times are not saved, and a player who leaves the track starts again.
