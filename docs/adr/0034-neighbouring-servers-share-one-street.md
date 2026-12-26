# 0034: Neighbouring servers share one street

- Status: accepted
- Date: 2026-12-24
- Decided by: Claude, building phase 7

## Context

Servers of one map each put townspeople and cars in traffic out around
their own players, on both sides of the edge. Two players a few metres
apart, on two servers, saw two different streets, and a player handed
over saw every car and person round them replaced.

## Decision

A car in traffic or a person on the street belongs to the server whose
area the place they start from is in. That server drives or walks them
wherever they go, over the edge too, until they are out of everyone's
sight.

- The message a server shows its neighbours ten times a second
  (`Across`) also says where its players within 300 m of the
  neighbour's area are. The neighbour puts its people and traffic out
  for them as for its own players, loads the ground they need, and shows
  them back every one within sight.
- Vehicles left standing are shown in the same way.
- What is shown and is nobody's is marked as `roaming`. Cars among it are
  solid to the players and the drivers of the server it is shown to;
  drivers and walkers wait for them and go round them as for their own.
- A server leaves a neighbour's side to it only while it hears from it,
  within the last second. When a neighbour is down, its side of the edge
  is filled as before.

The message's format changed, so `LOBBY_FORMAT_VERSION` is 2. All
servers and clients of a map must be of one version.

## Consequences and what is owed

- `check_shared` runs a street across the edge with a player on each
  side, compares every car and person within 100 m of the edge on both
  servers for a minute, and requires cars to drive over it.
- Servers know each other by name: a server's `--name` must be the name
  its neighbours give it, or none of this happens.
- What a neighbour shows cannot be spoken to, hired, got into or
  damaged from this side: walking 5 m past the edge hands the player over
  and then it can. A car that hits a neighbour's townsperson passes
  through them.
- Shops keep their own stock on each server, animals and loose things
  are still each server's own, and crowds, police and events are not
  shared.
- A server with players near an edge loads the ground round the
  neighbour's nearby players too.
