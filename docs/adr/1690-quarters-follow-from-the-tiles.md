# 1690: Quarters, their yards and their masts are worked out on both sides

Status: accepted
Date: 2027-01-01

## Context

Power was one switch for the whole map, and water and the telephone hung on it. For one quarter to
go dark while the next is lit, everyone has to agree where quarters are and where the things stand
that supply them. No open map tells where such equipment is, and a true one would be no business of
a game.

## Decision

- A quarter (`ow_geo::Quarter`) is a patch of about a square kilometre, made of whole tiles of level
  15. Which tile belongs to which quarter follows from its number alone. Quarters are made up and
  have no names.
- Each quarter has up to three things of its own: a yard with transformers and up to four poles,
  a house with pumps, and a telephone mast (`ow_built::lay_supplies`). They are put beside a street
  on open level ground when a tile is read, by the server and by the client alike, from the tile
  itself. They are invented, and look plausible rather than true.
- They are added after everything the tile holds, so that nothing that was there gets another
  number.
- A quarter in which there is no room for one of them still has that supply, and it can still fail.
  Then nothing stands there to be mended, and it comes back by a switch.

## Consequences

- No tile format changed, and nothing about where things stand is sent or saved.
- A change to how they are laid moves them in worlds that are kept. A fault holds its own place.
- Transformers and cabinets that were already on the map count as part of their quarter's supply.
