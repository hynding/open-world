# 1831: Shop floors, garages, halls of flats, ceilings and drains are furnished from what is there

Date: 2027-01-01. Status: accepted. Adds to 1741.

## Context

The shape of a room is worked out from a building's outline by whoever holds the tile. What stands in
it can be too. But what stands on a floor has to stop people in the same place for everybody, and must not
be in the way of those who work there.

## Decision

- `islands` puts up to six things on the floor of a shop: two rows beside the way from the door to
  whoever keeps it, 1.2 m from the walls where the stands are. What they are follows from what the
  shop sells. Bars, bakers and restaurants have tables instead and get none.
- The server asks `add_solid_islands` for the same things as boxes. A shop that does not trade or has a
  wall knocked in has none, to be seen or to run into.
- A garage has up to four things along its back wall, which leave 5.1 m for a car, and boards, a ladder
  and hooks on its side walls, which stop nobody. The steps to the house stay free.
- The halls of flats have letter boxes by the street door, and on each storey a pram, parcels or a plant
  by a wall, out of the way to the flats, the stairs and the lift.
- Each storey of a home, and each hall, has a lamp of its own kind. Nothing that hangs ends lower than
  2.1 m over the floor; where no model has that much room, the plain flat lamp is there.
- The server puts up to two things into each chamber of a storm drain, clear of the rungs, of the drains
  and of what lies there to be found, and one into some of the drains. They stop nobody.

## Consequences

- Nothing of it is in a tile, a save or a message, apart from the things in drains, which are there while
  somebody is.
- Officers and visitors feel their way round what is solid, as they do round walls.
- A shop whose room is less than about 9 m wide has no islands.
