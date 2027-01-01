# 1430: What is surely out of reach is passed over before it is measured

Date: 2027-01-01. Status: accepted.

## Context

A profile of the desktop game at a street festival, in a mall and on a busy street showed the same
pattern in several places: something near a player is looked for by measuring everything there is.
Each camera ray looked at every building of every tile. The server turned the place of everybody on
the street into Earth-centred metres to ask how far they are from every door, counter, car and bus.
And how far the sea stands above the last day's tides was worked out from 49 tide levels, two or
three times a frame.

## Decision

- `BuiltLayer::wall_between` leaves out tiles, and buildings of a tile, whose rectangle on the map
  does not touch that of the ray, widened by 20 m for what hangs out over a street.
- `town::apart_within` is `apart` with a reach. It gives up by latitude and longitude alone, with
  bounds that are never too short, and is used wherever the answer is thrown away beyond a reach.
- `Covers::add` and `laid_at_m` pass over roads and stretches that are farther aside than they are
  wide.
- `TideBefore` keeps the lowest and highest level of the day before for a minute of world time.

## Consequences

- Answers are the same, but for the tide before, which may be off by up to 3 mm within a minute. It
  decides only what is drawn. 17 recorded plays are the same to the byte as before.
- The server's step of the town takes about a tenth less, and the desktop game 7 to 12 % less a
  frame at a festival and in a mall, together with the sound (1431).
- New code that looks for what is near asks `apart_within`, not `apart` and then a comparison.
- A detail of a building that hangs out over more than 20 m needs `HANGS_OUT_M` raised.
