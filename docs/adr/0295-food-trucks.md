# 0295: Food trucks sell near shops

Date: 2026-12-28. Status: accepted.

## Context

Food trucks are a part of Los Angeles, at lunch and again in the evening. There were stalls on
market days, and between those nothing was sold out of doors.

## Decision

- A truck stops at a place where a car would be parked, at the kerb or in a car park, that is
  level, has at least three shops within 70 m, and has room before its window that is neither
  road nor wall nor tree. There are up to five such places in a tile, 200 m apart, and 60 % of
  them have a truck. They come from the tile's number, so they are the same every day.
- Trucks are there from 11:00 to 14:30 and from 17:00 to 21:30, unless the weather keeps most
  people in. As with stalls nobody sees one come or go. All of this is in the rule set
  `street`.
- No car is parked within 5 m of a truck's place: its own place, and in a car park the bays
  beside it. That holds while the truck is away as well.
- One is a shop like a stall: `ShopUnit::premises` says whether a shop is a room, a stall or a
  truck. It sells what restaurants sell. People who walk by stop at it as they do at a stall.
- It is drawn as `StandIn::FoodTruck`, with a kitchen behind the window. Clients hang lamps
  under the awning after dark, and the two nearest trucks give real light.
- Play messages stay at version 60, which has not been released without the new stand-in.

## Consequences

- `check_truck` buys from one, cannot walk through it, sees people stop at it, and sees it gone
  in the morning and at the end of the day.
- Trucks do not drive to their places, and cannot be driven or pushed by a player.
