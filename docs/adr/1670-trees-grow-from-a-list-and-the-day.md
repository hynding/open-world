# 1670: Trees grow from a list and the day

Date: 2027-01-01. Status: accepted. Changes what 0672 says of trees.

## Context

A tree that was felled came back whole when the town mended it. Nothing in the world was ever
young, and only one kind of tree bore fruit. Trees stand where the map has them, each known by its
place in its tile's list, and damage is written down by that.

## Decision

- **A grove** (`ow-built`, `grove.rs`) lists the trees that are not as the map has them: those that
  stand in place of one of the map and are still growing, and those the map does not have. An entry
  says where it stands, what it is, how large it gets, and how old it was on which day. How large it
  is now follows from that and the day alone.
- **The tile is made anew from the map's trees and the list**, on the server and on every client, by
  the same function. Trees that the map does not have come after all others, in the order they came,
  and one that is taken away keeps its place, so that no number ever changes.
- **The town plants a young tree** of the same kind where one was felled or burnt, after the days the
  `mending` rules give. In the wild a seed comes up there, which until now nothing did. A planted
  tree that was felled sprouts again.
- **Seeds come up by themselves** near old trees of the kinds that do that here: a handful of
  seedlings in a tile when somebody first comes there, and now and then one more, at most 8 in a
  tile and 1,500 in a world. They need open earth off the streets, what is paved and the beach.
- **Trees grow in 40 steps**, fast at first and slower later, over the years their kind takes. They do
  so twelve times as fast as in life (`growth.trees_pace`), or nobody would see it.
- **Eight kinds bear fruit**, each its own in its own season, once they are of age: oranges, lemons,
  avocados, figs, peaches, pomegranates, olives and acorns.
- **A server sends a player the list a tile at a time, and after that only what is new** (`Growing`).
  A new day is a message of a few bytes. Saves hold the whole list.

## Left out

- Coarser tiles, as seen from afar, show a young tree grown until somebody is near.
- Servers that share a map do not tell each other of their lists.
- Putting a tree of a place into a tile moves the numbers of those planted there. What is broken goes
  with the right tree, for that is held against where it stands.

## Consequences

- Play messages are at version 124 and saves at 21. An older save is still read: it has no list, and
  every tree in it is as the map has it.
- `growth.trees` at 0 has the town put grown trees there as before.
