# 0980: Drivers fill up at gas stations and charge at the kerb

Status: accepted
Date: 2026-12-31

## Context

Only players' vehicles used fuel. Gas stations stood empty, and the posts on street lights
charged nobody but players.

## Decision

- **A car in traffic has a share of a full tank or battery** and uses it as it drives, by the
  same rules as a player's car.
- **A driver who is low looks for a gas station beside the lane** and turns in. The way in, past
  the pumps and out again is made from the drawn station: smooth curves that a car can steer,
  that keep clear of the pumps, posts and walls, and that join a lane in its direction. A
  station without such a way is not used.
- **Ways are looked for in small steps**, one a tick, when a station comes near a player.
- **A driver waits on the forecourt** until there is a gap before going back to the street.
- **An electric car that is low parks by a charging post** and is plugged in with the same cable
  a player uses. It leaves when it is full enough. No other car takes its power meanwhile.
- The rules are `refuel.*`; `refuel.enabled` 0 has nobody turn in.

## Consequences

- On the built Santa Monica tiles 18 of 23 stations have a way in and out. The other five are
  passed by.
- Cars that leave the player's surroundings are forgotten with what is in their tank, as before.
- There is no line at a full station: a driver who finds no free pump drives on.
