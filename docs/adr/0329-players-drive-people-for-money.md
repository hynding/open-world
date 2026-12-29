# 0329: Players drive people for money

Date: 2026-12-29. Status: accepted.

## Context

Errands were the only work a player on the street could take, and they are done on foot. With cabs
on the road (0327) the other side of the wheel was missing.

## Decision

- The phone has a line to start and to stop driving people. Any car a player may drive will do.
- Somebody near who goes about their day waits where they are until the car stands by them. They
  use the agreement of people who are hired (`Hired`), marked as wanting only a ride: they do not
  follow the player, are not lost by distance, and are neither saved nor sent to a neighbouring
  server.
- They go to one of the places cabs go to, or to a shop, and pay what a cab costs. A ride in good
  time without a scratch to the car earns a quarter more, and they remember it kindly.
- Whoever sits in the car when the player gets out walks on from there without paying.
- Everybody a player has along rides free in a cab the player called.

## Consequences

- The work ends when the player leaves or goes over to another server.
- Nothing sent or saved changes: the words go through the prompt and what people say.
