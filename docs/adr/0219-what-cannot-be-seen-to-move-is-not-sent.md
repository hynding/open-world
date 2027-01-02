# 0219: What cannot be seen to move is not sent

Date: 2026-12-26. Status: accepted.

## Context

Everything within 1,000 m of a player that has changed at all is sent to them, up to twenty
times a second. Boats at their moorings, a seaplane on its floats and gliding birds change
on every tick by amounts nobody can see. With the seaplane eight players near the start were
sent 24,059 bytes a second each, over the 24,000 that `check_together` allows.

## Decision

- An entity is sent when some part of it has moved by more than `net.unseen_rad` as seen from
  the client's player: 0.0005 radians, about half a pixel of a wide screen. Until then the
  change adds up, and nothing is lost: it is measured from what was last sent.
- Turning counts by how far it moves the entity's ends.
- What comes to rest is sent once more when it stands exactly where it was last sent, as
  before, and everything is still sent in full once a second.
- A client in the server's own process is told everything, as before.

## Consequences

- The same eight players are sent 18,138 bytes a second each, a quarter less.
- The wire format is the same. What stands close is sent as often as before.
- Anything small and slow a long way off is drawn up to half a pixel from where it is, for
  up to a second.
