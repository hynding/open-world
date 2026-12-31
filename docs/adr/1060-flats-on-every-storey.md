# 1060: Flats on every storey, off halls with stairs

Date: 2026-12-31. Status: accepted.

## Context

A building of flats had one flat to walk into, behind its street door (0912). The storeys over
it were windows with nothing behind them.

## Decision

- **The street door leads into a hall** where there is room for one. Halls lie over one another,
  one for each storey that the windows outside show, with stairs in two flights and a lift behind
  them (1061), and a flat to either side. A narrow building has a passage beside the lift to one flat
  behind it. All of it follows from the outline, the storeys and the street door
  (`ow_built::flats_inside`), so every machine lays out the same. No tile changes.
- **A building that has no room keeps its one flat on the ground floor**: one that is too low or
  too narrow, has a bent front, or storeys more than 3.9 m apart.
- **A flat is known by its number in the building**, from which its name follows: 302 is the second
  on the third storey. The number is part of what says who lives there, for the doors of flats
  over one another have the same place on the map.
- **What works in a home works in a flat upstairs.** Its people are rung for, let visitors in, ask
  them to go, wake, call the police and run, down the stairs and out into the street. Bookcases,
  taps and doors are those of any home (0910, 0911).
- **The record of the building says what stands open**: a bit for the hall, and the numbers of at
  most two flats, in bits 46 to 58 that were spare. It is what already makes the walls that are
  drawn and those that are run into, on the server and on every client. Only the flats it names
  have rooms, so a building of thirty storeys does not cost sixty homes of memory.
- **A flat upstairs is forgotten 20 seconds after the last player left its storey**, sooner than a
  house, so that whoever goes from storey to storey finds doors that open. It waits up to a minute
  where somebody is about to call the police, and stays while a player is in it.
- **The view stays in the room.** Rooms tell of the walls inside the building, the flights of
  stairs and the top of the lift (`InnerWall`), which stop the camera as outer walls did. Beside a
  wall the picture begins as near as 0.12 m, and from inside a player's head they are not drawn.

## Consequences

- Play messages are version 108 (proposed): an older client could not read such a record. Saves,
  recordings and tiles keep their versions; older saves read as before.
- The street door stands open while anybody is near, as that of a visited house does.

## Left out

Buying a flat, townspeople who use the halls and stairs of their own accord, and officers who
climb them: they wait in the street until they see whom they look for.
