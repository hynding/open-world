# 1370: Old houses come down and new ones go up

Date: 2027-01-01. Status: accepted.

## Context

Shops come and go since 1270, but every house stood for ever as the map has it.

## Decision

- **What stands on a plot follows from the day and the number of the house**, as with shops. Nothing
  is kept or sent for a single house. `Rebuilding` holds how long a house stands (75 years in the
  middle) and how long the work takes (62 weeks), and goes to clients with the day in the message
  `OWLT`, which is version 2.
- **A house goes through six stages:** it stands, is fenced in and about to come down, is cleared
  away, has its floor, has its timber frame, is being finished, and then another stands there in one
  of five styles on the same walls. On 2024-01-01 most are as the map has them; about one in a
  hundred is a building site at any time.
- **Only plain houses are rebuilt:** up to 700 square metres and 12 metres high, on ground that is
  close to level, with room for a fence that is clear of roads and neighbours. Nothing with a name,
  a shop or a landmark in it changes, and all landmarks stay as they are.
- **The building keeps its place in the tile**, so that whatever knows a building by its number goes
  on working. Only the finest tiles are changed; from far off the map's house is seen, as it is with
  the building sites of large buildings.
- **A house that a player owns stays.** The server looks up its number and has the clients leave it.
- **A few people work there by day**, six days a week and not in the rain, and are heard. Passers-by
  talk of it.
- The rules are `rebuild`, with `rebuild.everywhere` to try each stage.

## Left out

Houses on empty plots, larger or smaller walls than before, machines at work, and apartment
buildings. A house that somebody is in while it is fenced in is not locked.
