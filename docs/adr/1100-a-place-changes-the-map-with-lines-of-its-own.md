# 1100: A place changes the map with lines of its own

Date: 2026-12-31. Status: accepted. Goes on from 0950 and 0951, and changes the last
consequence of 0951.

## Context

Whoever builds a place works among what the map has. Until now a house or a tree in the wrong
spot stayed there. It has to be possible to take such a thing away or put it elsewhere, for those
who use the place and for nobody else, and to undo it, keep it, share it and pass it on.

## Decision

- The tiles never change. A place, which is a mod, says what is otherwise in two sorts of lines:
  `without KIND LATITUDE LONGITUDE` for a thing that is gone, and `building`, `tree`, `light`
  and `street` for one that is put down. Something that is moved is one of each.
- A line knows a thing by its kind and where it is, within 15 cm. Numbers in tiles change when
  the map is built anew, places hardly do. A building is known by a spot 30 cm from its first
  corner towards its middle, since houses in a row share corners, and a fence by the mean of
  its points. In coarser tiles, where buildings have fewer corners, the nearest within 70 cm is
  the one. On the map of Santa Monica 10 of 79,850 buildings share their spot with another.
- What is put down holds all there is to say of it: a building its outline, heights, colours,
  style and shops. So it stands even where the map has changed, and can be put into a world with
  another map.
- Whoever reads a tile, server or client, lays the changes of all mods and places over it
  before anything is made of it. What is gone keeps its number in the tile, with nothing left of
  it, and what is put down comes after everything the map has. All that is worked out from a
  tile, such as walls, doors, shops, lamps and the ways of townspeople, follows by itself.
- One mod takes at most 200 things away and puts 100 down. `session.places_take`, 60 by default,
  is how many of both a player who does not moderate a server may have in a place there; with 0
  only moderators change the map.

Retaining walls, decks and piers, helipads, tram stops, poles with their wires, roads and the
hand-built landmarks cannot be taken: others stand on them or they are not one thing.

## Alternatives

- *Changing tiles on the server and sending them.* Then everybody has the change, players need
  a second source of tiles, and nothing is left to pass on.
- *Keeping the damage record of something as broken for good.* A felled tree and a fallen
  house leave a stump and a heap, and mending brings them back.

## Consequences

- Places, saved worlds, recordings and what servers send hold the whole text of a place already,
  so none of their formats changed. A program from before does not know the lines, so the play
  messages have a new version.
- Two places that take the same thing agree, and it is back when both are gone.
- A door that a player owns, or a broken wall, belongs to the house where it stood. A house that
  is moved is a new one there: whole, and nobody's.
