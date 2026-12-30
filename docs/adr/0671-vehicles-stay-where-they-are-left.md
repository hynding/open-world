# 0671: Vehicles stay where they were left

Status: accepted.
Date: 2026-12-30

## Context

The server holds the ground around every car and craft in the world, so each one that is left
somewhere costs a ring of tiles for good. For that reason cars from the kerb vanished when
everybody was far away, and only those near the player were saved.

## Decision

- A vehicle that somebody has used, that nobody sits in and that has nobody within 600 m is
  written down as a save would have it and taken out of the world. It is put out again when
  somebody comes within 450 m and the ground there has come.
- What is written down and what stands there go into the save together, the last used first:
  at most 128 cars and as many craft as before.
- A wreck that is left goes for good, as the town would tow it. So do scooters, dock bicycles,
  horses and boats of a berth, which go back by themselves to where they belong.
- A game of one's own that is loaded puts out no new car while its player has another
  somewhere. On a server the car by the start is put out again once it has been driven off.

## Consequences

- A car can be left at one end of the map and found there a week later, and holds no ground.
- Between 450 and 600 m a vehicle stays as it is, so that walking about there does not make
  it come and go.
