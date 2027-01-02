# 0500: Friends come in by an invitation of the player's own

Date: 2026-12-29. Status: accepted. Builds on 0060.

## Context

Whoever wanted a friend with them had to tell them a server's address, and then
where in the world to look. Anybody with the address could come in.

## Decision

- **Every player has an invitation: 16 letters nobody can guess (80 random
  bits).** Whoever comes with it is let in, is in that friend's group (0501) and
  starts beside them.
- **It is good for as long as its owner is there.** It is void once they leave
  the group or make another, and while they are away. A player who comes back
  within the time allowed for it has the same one again.
- **It travels in the address**, as `?invitation=`, before the `#sha256=` that says
  which certificate to expect. The same link opens the browser client, where the
  page is the address and the server is its `connect`.
- **A session can be for the invited only** (`session.invited_only`). Whoever has no
  invitation is refused and told so. Someone who was let in is known by the private
  number of their device from then on, so that a server that hands out a new
  invitation does not lock its players out. Being put out ends that.
- **A host can give out one of its own** (`HouseInvitation`): everyone who comes with it
  is in one group. That is what a server among friends uses.
- **The host supplies the random numbers** (`Secrets`), as simulation code has no source
  of its own. Without them no invitations are given out.

## Consequences

- An invitation is a secret like a private address: whoever it is passed on to can use it
  too. "Make a new invitation" ends that.
- On a server without encryption it can be read on the way, as everything else there.
- Server messages are at version 14.
