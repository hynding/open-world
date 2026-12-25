# 0097: Trams run on the tracks, and cars wait for them

Date: 2026-12-25. Status: accepted.

## Context

The world had railway tracks with nothing on them and no rails to be seen.
Where the map says that trams stop, people should be able to take one.

## Decision

- A built tile marks the tracks that trams run on as one way, with their
  points in the order the trams go, and has a `TramStop` on the track at each
  stop. Tracks that are not one way are crossovers. Tiles that lack these
  marks have no trams.
- `ow_traffic::Rails` joins the tracks of the tiles that are loaded and
  `Consist` is a tram on them: it lies over the pieces its length covers, goes
  straight on at a set of points, and can turn back. Neither knows of tiles,
  drawing or physics.
- `PlayServer` brings trams in where the loaded tracks begin and takes them
  away where they end, both out of sight. Every so many seconds one is due at
  each beginning. The rule set `trams` says how often, how fast and at what
  fare.
- At the end of the line, which is an end of the track with a stop near it, a
  tram stands and goes back on the track it came by, as far as the crossover.
  Others stay clear of that stretch from when it comes near until it is on
  its own side. Of two that come, the nearer to the end goes first.
- A tram brakes for whoever and whatever is on the track. It counts on cars to
  stop at crossings: where a tram is, and where it will be within 8 seconds,
  is closed to them. One that is on the track by then drives on off it.
- A tram is two cars of two halves, each half a replicated figure, so that it
  bends on curves. Riding one is riding a bus: both are a `Carrier` with a
  floor, doors and a fare.
- A track is drawn with its rails, which go on across a road, and sleepers,
  which do not.
- Play messages are version 25, for the new figure.

## Consequences

- `check_tram` has a player stop a tram, ride it and get off, with cars and
  buses crossing the tracks. No tram may go into a car.
- Trams keep to no timetable and do not know of the traffic lights.
- The townspeople do not take the tram yet.
- Trams stop where another server's land begins, as buses do.
