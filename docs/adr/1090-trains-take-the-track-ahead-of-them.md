# 1090: Trains plan a way and take the track ahead of them

Date: 2026-12-31. Status: accepted.

## Context

Trams run on pairs of tracks that each go one way, so two of them never meet. The main lines of
trains go both ways, often on one track, with points, yards and stations where a track ends. No
map says how trains are signalled there.

## Decision

- Trains have rails of their own, `ow_traffic::Rails` laid from the tracks a tile marks with
  `Trains`. A tram never uses them, nor a train the trams'.
- A train that comes in is given a way: a list of legs from where it is to where the known track
  leads on, or, for passengers, to a station where it ends. A way is dear on the left of two
  tracks, over sidings, and for passengers on lines that have none. No way is given that another
  train comes along.
- A train takes the pieces of track it could still reach if it braked now, and a bit more. Nobody
  else enters a piece that is taken or that crosses one. Behind another train it keeps a gap, and
  before points it waits where the two tracks are still a train's width apart.
- One that is held up by a train that comes towards it goes back after `railway.gives_way_after_s`.
  Behind a train that goes the same way it waits three times as long. One nobody sees is taken away.
- Where the ground a server holds ends, and every player is far, a train goes out car by car. With
  a player on board it stops there.
- When a player is by a station, one that calls there is sent rather than another.
- Where no line leads and no piece of track is, there is no train. Nothing is made up between two
  tracks that the map does not join.
- The rules are `railway.*`: how often, how many, how fast, how long, and what share is freight.

## Consequences

- Trains keep clear of each other without signals on the map. There are none to be seen either.
- There is no timetable, and a train is not the same one that was seen an hour before.
- The way is planned over the ground a server holds, about 1.5 km across, and again as more arrives.
