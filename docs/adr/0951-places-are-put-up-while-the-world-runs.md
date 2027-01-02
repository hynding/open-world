# 0951: Places are put up while the world runs

Date: 2026-12-31. Status: accepted. Goes on from 0480 and 0452.
The last consequence is changed by [1100](1100-a-place-changes-the-map-with-lines-of-its-own.md).

## Context

The mods of a world are chosen before it starts. Whoever builds wants to see what they do as
they do it, and so do the others in that world.

## Decision

- What stands is a list, the resource `PutUpPlaces`, apart from the mods the world began
  with. Players ask for changes with a `PlaceAsk`: a whole place, as text, or the number of
  one to take down. Whoever runs a server can keep the list in a file.
- A place is always sent whole. The server and each player compare it with what stands, thing
  by thing: what did not change keeps its body, its mesh and whoever stands on it. A place
  that changes is whole again where it was broken.
- A place counts as the same when its device and its identifier are. Only that device, a
  moderator or whoever plays alone changes it or takes it down.
- `session.places_each`, 4 by default, is how many a player has up at once, and with 0 only
  moderators put places up. There are 8 at most, with 8,192 pieces in all, mods counted in.
- Across a network a player is answered once a second. What comes sooner waits, and a newer
  version of a place takes the turn of the older.
- What is put up runs nothing: a mod with a script, rules, items or files is refused.
- Recordings hold each change of the list, in their version 9.

## Consequences

- The play messages are version 98: `Modded` tells of places one at a time, and of how high
  the ground is under their things.
- A place shares the ids of broken landmarks: its things have the numbers from 4096 on.
- Traffic and townspeople do not go round what is put up on a road or a pavement. Cars stop
  at it as at any other landmark.
- What stood on the ground before, such as a tree or a house of the map, stays.
