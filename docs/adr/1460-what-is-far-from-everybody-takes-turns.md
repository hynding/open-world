# 1460: Players spread over the map cost what is near them, and the far takes turns

Date: 2027-01-01. Status: accepted.

## Context

Thirty-two scripted players in one street were easy for a server: play took 5 ms of the 17 ms a
tick has. The same thirty-two spread over the map brought it to 9 ticks a second instead of 60.
Each of them has streets, cars and people of their own, and nearly every step looked through all
of those for each car, person and player, so the work grew with the square of the number.

## Decision

- **Whoever asks what is near a place looks at near tiles and squares only**: `NearTiles` for what
  is sorted by tile, `StreetMap` for paths, `traffic/near.rs` for cars. What they give is the same,
  in the same order, as a look through everything, so play does not change.
- **From twelve players on, cars and people on foot more than 60 m from every player move on in
  one tick of three**, by what they would have gone in three (`turns.rs`, rules under `crowd`).
  Clients are sent the world in one tick of three in any case. ADR 0031 does this for views.
- **From twelve players on each is told how they are with every second update.**
- **A server may be asked for 30 or 20 ticks a second.** Every step takes its length from the
  clock, and updates say how many ticks there are in a second.

## Consequences

- On a 4-core cloud machine that runs the players as well, a server steps this often a second:

  | Players | Asked for | Before | Now |
  | --- | --- | --- | --- |
  | 32, far apart | 60 | 9 | 51 |
  | 32, far apart | 30 | | 30 |
  | 64, in one street | 60 | | 60 |
  | 64, far apart | 20 | | 17 |

- So one server holds 32 wherever they are with 30 steps a second, and 64 only while many of them
  keep together. More who are far apart are for several servers (ADR 0032).
- What is left grows with the number of places where somebody is, and no part of it stands out.
- A new search through the town, traffic or what can break goes through one of the three above.
- With fewer than twelve players everything is as it was: 17 recorded plays are the same but for
  the number of the message format in them.
