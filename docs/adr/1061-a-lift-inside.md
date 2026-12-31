# 1061: A lift between the halls of a building of flats

Date: 2026-12-31. Status: accepted.

## Context

Lifts went up the outside of the wall from the street to the roof, for there was nothing
inside. Buildings of flats now have halls over one another (1060).

## Decision

- **There is a cabin on every storey**, drawn with the walls, behind doors that open only where the
  lift is. Whoever is in it when it arrives stands at the same place in the cabin of the other
  storey. No floor moves, so no engine has to carry anybody, and a player on a slow line is not
  shaken.
- **Its doors are things of their own** that slide, as the doors in homes are (0832): the walls of a
  whole tile are remade when a record changes, which is too much for a door. They are solid while
  shut, and do not shut on anybody in the doorway; those inside are told what the lift waits for.
- **It is called and sent as lifts are**: the use key before the doors calls it, and in the cabin
  opens a list of floors, with the roof where the building had a lift to it. Calls are kept in
  order. A ride takes as long as `LiftRules` say, and a power cut halts it as it does others.
- **The lift outside stays** for whoever stands in the street, as a line in the list at the street
  door. In the halls only the one inside is offered.

## Consequences

- One building has two door leaves for each storey, 58 in the highest here.
- With two players in different storeys the second waits, as in life.

## Left out

A shaft to be seen, and somebody of the town in the lift.
