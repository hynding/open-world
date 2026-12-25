# 0046: Servers say what they are to whoever asks

Date: 2026-12-25. Status: accepted.

## Context

To play with others a player had to be given one server's address and type
it. The multiplayer plan asks for a server browser. A public register of
servers needs somebody to run it, and nobody does yet.

## Decision

- Anyone connected may send `Ask` without having said hello. The server
  answers `About`: its name, the version it speaks, how many players it has
  and how many it holds. Asking is not joining: nobody is told and no place
  is taken.
- The list of servers is a text the player has, an address to a line. Where
  the list comes from is the host's business: a file, a page's address, and
  later a register, with no change here.
- `ServerBoard` holds a connection to each of up to nine servers, asks every
  five seconds, and gives lines to show: name, players, and how long the
  answer took. A server that is down, silent, full or of another version is
  shown as that and cannot be chosen.
- The host makes the connections, through a function that never waits, so a
  server that is not there does not hold a frame up.
- The board is shown while the player is in no session, and comes back with
  the reason when a server refuses them, puts them out or is lost.

## Consequences

- A server's name and how full it is are known to anyone with its address.
- The delay shown is measured from one frame to another, so it is up to two
  frames too long.
- The names on a list are what each server says of itself; they are cleaned
  like players' names, and are not proof of who runs it.
- The interface draws talk and notices under the names of places now. Before
  they were left out while names were on.
