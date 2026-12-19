# 0031: In a crowd, far things take turns

Status: accepted, 2026-12-19.

## Context

Phase 7 asks for a hundred or more players in one server region. The
shared-session check (decision 0028) has eight. A new headless check,
`check_crowd`, puts a hundred clients on the same slow in-process network
(150 ms each way, one unreliable message in fifty lost), stands them in
rows and walks them out in a fan for 12 seconds.

As first run it found a fault in what each client is sent (decision 0027).
With everyone moving, a client's 64 kB a second budget is full every send.
Entities were ranked by distance alone, so the nearest took the whole
budget each time and the far ones were never sent again. After
`net.keep_seconds` the client forgot them. Each client was shown about
half of the 99 others, and 21 just after joining.

## Decision

- **Held entities are ranked by how long they have waited, eased by
  distance.** The rank is the ticks since the entity was last sent to
  this client, times 10 m over (10 m + its distance). A near entity
  still comes first at equal waits, and a far one's turn always comes.
- **An entity the client has not been told of for `net.keep_seconds` is
  sent as new**, in full and ahead of the rest, because the client will
  have dropped it.
- **`check_crowd` is part of the play checks**, taking the physics
  adapter like the others. It fails unless every client is shown all 99
  others after the walk, the most any client is sent is under 72,000
  bytes a second (the budget plus the status and who-is-here messages,
  which are outside it), and the eight people nearest a player are
  shown within 2.5 m of where their own screens have them.

Measured on the null adapter: everyone welcomed and on foot 0.35 s after
the last joined; every client holds 99; 66 to 67 kB a second each;
nearest eight within 1.12 m; 206 entities in the session.

## Consequences

- With few players nothing changes: the budget is not full, so nothing
  waits.
- In a crowd a far player is refreshed less often than `net.far_every`
  says. How stale that looks at a distance is not measured.
- The lobby's `session.max_players` default stays 32; a server for a
  crowd sets the rule.

## Not shown

- What a tick costs the server with a hundred players, in real time.
  The core may not read a clock; the earth adapters' tests time it.
- More than a hundred, a crowd that fights or drives, and a crowd in a
  drawn client.
