# 1620: Bars are shops that open when the others shut

Status: accepted
Date: 2027-01-01

## Context

The plans name nightlife, but tiles left bars, pubs and clubs out, for no kind of shop was open at
night. Streets were empty from nine in the evening.

## Decision

- A bar is a `ShopKind` like the others, open from five in the afternoon until two at night, so hours
  may now run past 24. Whoever needs to know whether one is open asks `ShopKind::is_open`.
- It is told from map categories by whole words: a barber, a juice bar and a shop for bar supplies
  are none. It sells soft drinks, water, sandwiches and peanuts. What people drink there is not said.
- How full it is on a night follows from the day of the week, the hour and the weather, worked out by
  the core from rules under `night`. People stand before its door, a few who walk by stop there, and
  the streets near by have more people on them while it is open.
- Inside, the tables are laid as in a cafe, with a jukebox and a floor where some dance. The jukebox is
  a replicated thing, and each client plays its music, as it does for radios.
- No visitors are sent in to shop there, no goods are brought there and nobody plays music outside.

## Consequences

- No format changed: a tile writes the kind in the byte it has for it. A tile from before has no bars,
  so built tiles have to be made again for them.
- Everybody in a bar is an adult, as everywhere in the game.
