# 0670: A save holds everyone in a world

Status: accepted. Builds on 0015 and 0522.
Date: 2026-12-30

## Context

A save held one player. A dedicated server had none at all: when it was stopped, everything
its players had changed, bought and done was gone, and while it ran it kept the place of
somebody who left for two minutes. Of a game with friends in it, only the host's part came
back. The dog, what hurt, the law's attention and any vehicle left more than 60 m from the
player and from a house of theirs were lost by anyone who saved.

## Decision

- Save format 13 adds the other players in the world, each known by the private number of
  their device, the dog and whose it is, what hurts, how wanted a player is, and since when
  things are broken (0672). Versions 4 to 11 are still read; 12 belongs to building by hand.
- `PlayConfig::lasting` says for whom a world is kept: `Briefly`, as before, `WithFriends`
  for a game of somebody's own, or `ForAll` on a dedicated server.
- A server's own save is marked as one. It has no player of its own: everyone is among the
  others, and the first to come in inherits nothing.
- Whoever leaves a world that lasts is put aside with no end to it. When it is loaded again
  they are put aside once more, and the lobby is told the numbers it may let in without an
  invitation (`KnownDevices`). At most 1,024 are kept; those away the longest go first.
- The dog waits where its owner left, for as long as it takes, and follows nobody else.

## Consequences

- A device's number is the only proof of who somebody is, as for bans and moderators. A
  player on another device starts anew.
- The numbers are in the save. The file of a server's world is as private as its list of bans.
- A returning player finds their things, houses, company, errand and missions as they were.
  The car they drove may have been taken since.
