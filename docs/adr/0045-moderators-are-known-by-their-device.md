# 0045: Moderators are known by their device

Date: 2026-12-25. Status: accepted.

## Context

Only whoever runs a server could put someone out, from its console, and
that person is seldom watching. A player could stop hearing another, but not
stop being heard by them. The multiplayer plan asks for roles and for
blocking (0028 left both for later).

## Decision

- There is one role besides player: a moderator, who can say `/kick NAME`,
  `/ban NAME`, `/unban NAME` and `/say TEXT` in the chat. What they ask is
  done as if it had been asked at the console, on the same tick, and the log
  says who asked.
- A moderator is known by the private number of their device, never by name:
  anyone can take a name. `ModeratorList` holds the numbers, reads and writes
  as text like `BanList`, and is kept by the host in the same way.
- Only whoever runs the server appoints and dismisses moderators. One
  moderator cannot put another out.
- `/block NAME` keeps two players from hearing each other, whichever of them
  asked; `/mute NAME` still only stops the asker from hearing. Both last as
  long as the server runs.

## Consequences

- Someone who copies a moderator's device number is a moderator. The number
  is sent only to the server, and is as safe as the connection, which has no
  encryption of its own yet.
- A blocked player is still seen, and can still be bumped into.
