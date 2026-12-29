# 0510: Weather differs from place to place

Date: 2026-12-29. Status: accepted.

## Context

Decision 0014 left the weather one sample for the whole session, taken where the first player
is, with the shore's weather everywhere. The plan asks for fronts that cross the map, and for
a coast that is cooler and greyer than the canyons behind it.

## Decision

- A `Climate` knows its `Coast`: a coarse outline of the land, in the core. A server and a
  client both know from it how far from the sea a place is, before any of the map is there.
- `WeatherModel::site` turns a latitude, a longitude and a height into a `Site`: how far
  inland it is, how high, and how much later than at the pier changes of the weather come
  there. Fronts cross from the west-north-west at 11 m/s, so rain is over Malibu some twenty
  minutes before it is over Santa Monica. The weather stays a pure function of the seed, the
  clock and the place.
- Each player has the weather where they are, at their height. What they ride, drive and wear
  goes by it, and so does their phone. What goes on around everyone (people out, traffic,
  waves) goes by the weather on the ground where the first player is, as before.
- `weather.place_scale 0` has it the same everywhere.

## Consequences

- Play messages are version 74: a status also says where the low cloud is (0511).
- Recordings made before drift, since the weather they ran under is another one now.
- Two players far apart share one state of the streets and the sea.
- Hills do not yet bend the wind, and rain is no heavier over them.
