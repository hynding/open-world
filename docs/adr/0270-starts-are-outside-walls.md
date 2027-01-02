# 0270: A start within walls is moved outside

Date: 2026-12-28. Status: accepted.

## Context

A session can start at any latitude and longitude. One in the middle of a building put the player
between its walls and under its roof, with no way out.

## Decision

- Once the ground under the start has come, a start within a building is moved to the nearest
  place outside that is 1.5 m from any wall and dry, up to 150 m away. The car and all else that
  is put out by the start goes with it, and the log says how far it was moved.
- Within 8 m of a shop's door it stays: shops have rooms and an open door. So does a start from a
  save, one on a deck and one in the air, which are where they are on purpose.
- Where a road or a deck hangs less than 2 m over the ground at the start, as at the end of a
  bridge, nobody could stand under it: the start is on top of it, for the player, the car and
  what lies about. A physics adapter may show a deck only after its first step, so it is looked
  for again in the first few ticks.
- The car and what lies about go to the nearest place that is neither in the sea nor in a pool,
  up to 220 m away.

## Consequences

- A recording made before this of a session that started within walls plays otherwise now.
