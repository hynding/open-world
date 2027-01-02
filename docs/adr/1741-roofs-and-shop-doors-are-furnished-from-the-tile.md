# 1741: Roofs and shop doors are furnished from the tile, not in it

Date: 2027-01-01. Status: accepted. Adds to 1571.

## Context

What stands in yards is written into tiles, for only whoever makes those knows the ground there. On a
roof and at the door of a shop the height is known from the building. What is before a shop also has
to follow what the shop has become since, which no file holds.

## Decision

- `roof_things` puts air conditioners, ducts, skylights, tanks, beds and washing on flat roofs from
  90 m² on, one to each 190 m², five at most. It draws from a list for work, one for flats and one for
  houses. Some want a high roof. It keeps 1 m from the edge and clear of the machines, pads, solar
  tables and billboards that are there.
- `shop_door_things` puts one thing beside the door of three shops in four, and a second one of some,
  from a list for each of the kinds of wares. Its back is to the wall, out of the way to the door and
  of those who walk past. A shop that does not trade has none.
- Both are found by whoever holds the tile, the same for all, and have numbers of their own: from
  2^26 on roofs, eight to a building, and from 2^27 at doors, sixteen to a building.
- When a building or a wing of it falls, the server brings down what was on its roof, and when it is
  built again that stands there again.

## Consequences

- Nothing of it is in a file, in a save or in a message until somebody breaks it.
- A building with more than eight shops has nothing before the ninth.
