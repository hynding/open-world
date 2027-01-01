# 1270: Shops close down and others open

Date: 2026-12-31. Status: accepted.

## Context

People move house and change their jobs over the years (decision 1152), but every shop stayed as
the map had it for good. The feature list asks for town life over time: shops that open and close.

## Decision

- **Who has a shop follows from its number and the day** (`ow_built::Lets::now`). On 1 January 2024
  every shop is as the map has it. A business then holds out for 3 to 9 years, sells everything off
  for three weeks, leaves the shop empty for some weeks, and another comes, mostly of the same
  kind. The day is all that is kept or sent, so that nothing is lost when time is skipped.
- **It is a change of the map** like a house that a player moved (decision 1100): `Changes` carries
  the day and the rules, `Place` says at what stage a shop is, and tiles that would differ are read
  anew. The server, its walls, the pictures and the browser's worker all see the same shop without
  code of their own. A tile is only read again when a shop in it reaches another stage.
- **The server tells every player** in a message of its own (`ShopLets`, magic `OWLT`), when they
  join and each morning. Shops change over at 4 in the morning, when hardly anybody sees it.
- **Windows say how it goes:** a sale, a lease sign and brown paper over the glass, "opening soon",
  or balloons and flags on the awning. Goods, tables and names are left out where nobody trades.
- **A shop that a player owns stays** for as long as they own it, and one that closes down is saved
  by buying it. A sold one may change on the next morning.
- Filling stations never change, because the pumps are theirs.
- The kinds that may follow each other, and every length of time, are rules (`tenancy`).

## Left out

Empty shops are not locked: whoever goes in finds a bare room. Shops do not open where the map has
none, and houses are not built or torn down over the years. Two servers side by side each keep the
shops of their own players only, so that a shop at the very edge may differ from one to the other.
