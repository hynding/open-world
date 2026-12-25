# 0164: Somebody plays outside some shops, and people stop to listen

Date: 2026-12-25. Status: accepted.

## Context

People on the streets walked, sat, crossed and took buses. Nothing on a
street drew them, and there was no music but the radios of cars.

## Decision

- Whether somebody plays the guitar outside a shop follows from the shop and
  the two hours of the day it is, so every server and every visit agrees. By
  default 12% of shops have somebody, from 11 to 22 in fair weather.
- They are townspeople like any other. They can be talked to, run from
  trouble, and walk on when their turn is over.
- They stand by the wall beside the door, off the road, clear of other doors.
  Where there is no such place, nobody plays.
- Half of those who walk by on that side of the road stop for up to a minute
  and a half, at most six at once, and some leave a dollar. A player can give
  one too, and is remembered for it.
- What is heard is a station of the radio with one guitar that is on no dial.
  Its songs follow from the time and from who plays, so everyone near by hears
  the same, and only the pose is sent.
- All of it is in the `street` rules.

## Consequences

- There is a new pose, and play messages go to version 31.
- Someone who plays costs four entities: themselves and the open case.
- While someone plays near by, no car's radio is heard on foot.
- The drawing of arms used to stand up those who sat on a bench. It now leaves
  them sitting.
