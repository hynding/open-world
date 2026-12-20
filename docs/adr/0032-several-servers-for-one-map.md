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

- **Neighbours show each other who is near the edge.** Ten times a
  second a server gives each neighbour an `Across` message: its players
  within 150 m of that neighbour's area, and what they drive or ride, as
  it would show them to a client. The neighbour puts them in its own
  world to be seen. They cannot be touched, talked to or collided with
  there. It drops them when they are not renewed for a second. A server
  no longer hangs up on a connection that gave a message with the key,
  so the host can keep one open.

- **Neighbours keep one clock.** The `Across` message also carries the
  moment in the sender's world. A server that hears a neighbour is more
  than a second of play ahead puts its own clock forward to theirs. The
  clock furthest on leads, so any number of servers settle on one hour
  without a leader, no clock runs back, and since the weather is read
  from the hour, the sky is the same on both sides of an edge. Servers
  started minutes apart, or at different hours, used to stay that far
  apart. A clock held at one hour by its rules is left alone. Play
  messages are version 12.

- **Players over the edge have their names.** `Across` carries the
  names of the players it shows. The server that takes it tells its own
  clients, in the roster, who each of those figures is and which server
  they are on (`Roster::across`, from the `SeenAcross` resource), apart
  from the members of its own session. A client draws the name over the
  figure as it does for a member, and its log says who is in sight on
  another server. Play messages are version 13.
- **A client is shown its own player twice.** Updates may be lost, and
  one that first shows an entity is not said again until the refresh a
  second later. For most entities that is a late arrival; for the
  client's own player it is a second with nothing to follow, which the
  longer check met on the walk back. The server now says which entity
  is a client's own (`PeerView::set_own`), and that one is sent in full
  a second time when it is new or looks different.

`check_handover` runs two servers with a half of the coast each, on
separate slow networks. A player walks east over the edge and back.
Measured on the null adapter: handed over 20.8 m east of the start (the
edge is at 15 m); 0.35 s between being told to move and standing on the
other server; put 0.78 m from where the first server had them, which is
what they walked meanwhile; seen by the second server's player and no
longer by the first's; two handovers for there and back and none while
standing. A handover with the wrong key is not taken, and one with the
key arrives with the money it names. Throughout, every player is shown
every other on both servers; a player walking up to the edge is shown to
those on the far side within 2.2 m of where their own screen has them.

## Consequences

- A server whose clock is put forward skips that much of its day at
  once: shops open or shut and the weather turns in one tick. It
  happens when servers first hear from each other, and after one has
  stood still. A recording of a server with neighbours does not replay
  exactly, since what the neighbours said is not in it.
- The check starts the two servers half an hour apart and finds them
  within 2 s of each other before anyone crosses.

- A player without a private number (one in the same process) is never
  handed over.
- The key crosses the network in the clear, like everything else until
  connections are encrypted (owed from phase 6).

## Not done

- **Only players are seen across the edge**, with what they drive or
  ride. Each server still makes its own townspeople, traffic and animals
  on both sides of it, seen only by its own players, and none of those
  cross. Players on the other server are named, and are not in the list
  of who is here.
- A player handed over is seen by nobody on the server they left for
  about half a second, until the other server shows them back.
- A client's lead of its own player stops at a figure shown from across
  the edge, though its server lets them walk through.
- **Only walkers cross.** Someone driving, flying, riding, swimming on a
  board or falling stays with their server past the edge.
- What is not in a handover is lost: stamina, the scenario step, a pet,
  a fish on the line, the panel that was open.
- Damage and the world's clock and weather are each server's own.
- No server finds its neighbours or shares load by itself: areas are
  given when the servers are started.
