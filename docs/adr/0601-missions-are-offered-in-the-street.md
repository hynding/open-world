# 0601: Townspeople offer missions, each to one player at a time

Date: 2026-12-30. Status: accepted. Follows 0600.

## Context

Missions could start from a menu, or be found. A world shared by many players
has one of everybody.

## Decision

- **Whoever offers a mission stands in the street and calls out** to players
  who come within `missions.hails_within_m`. The use control starts the talk,
  before anything else that is in reach. The phone lists the missions there are
  under `8 Jobs`, nearest first, and marks the way to one.
- **The cast are townspeople** like the others: they are drawn, walk, ride
  along, remember what was done to them and can be pushed. While they have a
  part they do not run off, and nothing else of the town takes them.
- **One player is on a mission at a time**, on one mission at a time. For the
  others its giver is busy. Challenges and missions put each other down.
- **Harming or losing somebody who matters fails the mission** unless its file
  has a way for it. Losing is being `missions.loses_beyond_m` away.
- **A save and a handover to another server hold it**: which have ended and how,
  and the one a player is on with its checkpoint and where its people are.
  Saves are version 11 and server messages 15; older saves are read as before.
- **Sessions about something else have none.** With a scenario of steps nobody
  calls out.

## Consequences

- A mission that was done can be done again from the phone, to see where the
  other answers lead.
- Friends can go along on a mission, but it is one player's, and they alone get
  what it pays.
- Recordings do not hold the missions, as they do not hold landmarks: whoever
  plays one back gives those the world has.
- `missions.enabled` 0 leaves them out.
