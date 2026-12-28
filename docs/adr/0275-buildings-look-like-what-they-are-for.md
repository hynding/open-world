# 0275: Buildings look like what they are for

Date: 2026-12-28. Status: accepted.

## Context

The map says what many buildings are for: churches, workshops and stores, greenhouses, schools,
offices, flats. We drew the front of every building by its size alone, so a church had rows of
flats' windows and a warehouse had none of the doors that lorries use.

## Decision

- Built tiles say from format version 9 what a building is for, where it is one of a few kinds
  that are to be seen from outside. Each that is named takes two bytes.
- Churches, workshops and greenhouses have plain walls with things of their own on them:
  pointed windows of coloured glass; ribs, rolling doors and a strip of windows under the roof;
  bars between panes. These are flat pieces before the wall, and the picture of windows that
  all others share stays as large as it is. They keep clear of doors, and a building with a
  hole in it or a shop in it has none.
- What the map calls a house is drawn as one, with a pitched roof, a front door and a garage,
  up to 17 m high and 2,500 m² large. Size alone took one in four of the houses here for a
  block of flats, most of them on the hills.
- Offices are more often of glass and schools of brick, and flats are never halls or glass
  towers.
- The pipeline gives a church a steep roof, and a large one a tower at a square corner of it, a
  building of its own that is solid as others are. Mobile homes have low roofs.
- A bell hangs in each tower and strikes the hour from 8 in the morning to 8 in the evening.
  Nothing of it is sent: every client works it out from the clock and the tiles.
- Only what the map calls a church, chapel or cathedral gets a church's look. Of temples and
  other places of worship the map does not say enough to draw them rightly.

## Consequences

- Built tiles must be made again. Older ones read as before, with nothing said.
- Where towers stand and what is painted on walls is ours, not the real building's.
