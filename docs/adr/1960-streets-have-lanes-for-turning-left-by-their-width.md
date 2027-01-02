# 1960: Streets have lanes for turning left where their width has room

Status: accepted
Date: 2027-01-02

## Context

Real junctions of larger streets have a lane for turning left. The map data in use has no lanes: the
Overture transportation schema gives a width, flags and turn restrictions, and no number of lanes or
turn lanes. The pipeline gives each road a width by its class.

## Decision

- `LeftLane::of` (`ow_built`) works out from a road's width, length and the ways on from it where
  those who turn left do so. A street of one lane each way and 9 m or more has a lane of 3 m in its
  middle for the last 14 to 34 m before the lights. Of three lanes one way the first is for turning
  left alone. A main road of two lanes each way has no room for a fifth, so the lane by the middle
  stays for both.
- It is not written in the tile. What is painted and where traffic drives are both worked out from it,
  so they agree, and no tile has to be made again.
- To traffic it is not a lane of its own but a way aside in the one lane there is
  (`Lane::bends_to_m`): left turners go to the middle, the others to their edge, also those who come
  out of the junction past it. Nobody overtakes there.
- The rule `traffic.left_lanes` at 0 has traffic drive as before. The paint stays.

## Consequences

- Should a map with lanes be used one day, `LeftLane::of` is the one place to ask it.
- A bus or a bicycle turns left from the middle lane too.
- A street with a length below about 80 m between two junctions has none.
