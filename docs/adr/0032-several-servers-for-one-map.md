# 0032: Several servers for one map, and a player handed between them

Status: accepted, 2026-12-19.

## Context

Phase 7 names a large shared world: several servers each running part of
the map, with players handed between them (catalogue NET-07). Until now
one server ran the whole of a region for everyone in it.

## Decision

- **A server may be given an area and neighbours.** `PlayConfig::area`
  is a box of latitude and longitude (`ServerArea`); `neighbours` lists
  the other servers by name, address and area. With no area a server
  has the whole map, as before.
- **A player on foot who is 5 m past the edge, inside a neighbour's
  area, is handed over.** The server writes a `Handover` (their private
  number, name, place, facing, health, money and belongings), sends
  their client a `MoveTo` with the neighbour's address, and takes them
  out of its world. The 5 m on each side means someone standing on the
  edge is not passed to and fro.
- **The host carries the handover.** The server puts it in the
  `Handovers` resource; the host gives it to the neighbour by any means.
  A neighbour takes one that arrives at its own door as a message, from
  a connection that need not have said hello, only if it carries the key
  both servers were started with (`ServerKey`). The core names no
  transport between servers.
- **The neighbour keeps the place like that of a player who left a
  short while ago**, by private number, so the client's hello puts the
  player where they were with what they had. A hello now says whether
  the client was sent (`Hello::handed`); a server waits up to 5 s for
  the handover of such a client before it starts them as new.
- **The client moves when its host gives it a new connection**
  (`Client::move_to_server`): what the first server sent is forgotten
  and it says hello again. Play messages are version 10.

`check_handover` runs two servers with a half of the coast each, on
separate slow networks. A player walks east over the edge and back.
Measured on the null adapter: handed over 20.8 m east of the start (the
edge is at 15 m); 0.35 s between being told to move and standing on the
other server; put 0.78 m from where the first server had them, which is
what they walked meanwhile; seen by the second server's player and no
longer by the first's; two handovers for there and back and none while
standing. A handover with the wrong key is not taken, and one with the
key arrives with the money it names.

## Consequences

- A player without a private number (one in the same process) is never
  handed over.
- The key crosses the network in the clear, like everything else until
  connections are encrypted (owed from phase 6).

## Not done

- **Nobody sees across the edge.** A player near it is not shown the
  people, cars or animals on the other side, and they are not shown
  them, until they cross. Each server still makes its own town, traffic
  and animals around its own start, and none of those cross.
- **Only walkers cross.** Someone driving, flying, riding, swimming on a
  board or falling stays with their server past the edge.
- What is not in a handover is lost: stamina, the scenario step, a pet,
  a fish on the line, the panel that was open.
- Damage and the world's clock and weather are each server's own.
- No server finds its neighbours or shares load by itself: areas are
  given when the servers are started.
