# 1852: Houses on hills have stilts or stepped foundations

Status: accepted
Date: 2027-01-02

## Context

A house had its walls down to the lowest corner of its ground, however steep that was, and looked
like a tall box set in the hill.

## Decision

- Which houses stand on stilts is settled once, when the tiles are made (`stand_on_stilts`), for it
  moves the base of the house up to just under its floor. Everything that counts from the base
  then goes on working: storeys, windows, doors, sections of wall, rooms, the roof.
- It takes a fall of 2 to 9 m across the house and walls of 2.5 m over that, and a front door and
  garage in walls that the hill reaches. The share that do is by style.
- `Stilts` keeps how far the ground is under each corner. Posts, braces and beams are worked out
  from that, and are solid. The middle of each side stays free of braces, so people walk in.
- A deck is before the wall furthest over the ground that has nothing in the way: no building,
  road, fence or tree.
- Other homes show a concrete foundation that goes down the slope in steps. It is only drawn, and
  only close by.
- A house that is picked up is put down with walls to the ground (`Building::grounded`).

## Consequences

- From far off a house on stilts is drawn as before.
- The glass doors onto a deck are painted on the wall and do not open.
- Houses on stilts are not torn down and built anew.
