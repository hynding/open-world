# 1343: What goes on round about is for every player, not the first

Status: accepted
Date: 2027-01-01

## Context

Some of what happens near players looked only at whoever had joined first. A lost walker and an
aeroplane in trouble came about near them alone. Their weather said whether people were out at the
playgrounds and flower beds, whether bees hung in a tree and whether an aeroplane could land, though
it may rain at one end of the map only. Three people who cut flowers, and two homes that stand open
for visitors, were all there were for everybody on a server together.

## Decision

- Where something can happen near several players, a lot says near whom. With one player nothing is
  drawn, so replays of games played alone are as they were.
- What goes on at a place goes by the weather of the nearest player
  (`PlayServer::weather_near`).
- The most there may be of something counts what is near by: flower cutters within 90 m, and open
  homes within 250 m of a door, with one more home for each further player there.
- A walker who is brought back thanks everybody who was with them, each in full, as missions do.
  Whoever leads and goes more than 90 m ahead has left them behind: they sit down, and somebody else
  can help them.

## Consequences

- New things near players use `weather_near`, and not the weather of the session.
- One building still has two flats open at once at most: its record has no room for more.
- Courts, tracks, golf, chess and the town's own day still go by the first player's weather.
