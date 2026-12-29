# 0298: Garbage trucks empty the bins at the kerb

Date: 2026-12-29. Status: accepted.

## Context

Buses were the only traffic with work of its own to do on ordinary streets. Once a week each
street of the region has wheeled bins at its kerb, and a truck that lifts them with an arm.

## Decision

- The rule set `collection` says when. There are five rounds, Monday to Friday, and every
  neighbourhood (a block of 4 by 4 tiles of the map) is on one of them by its number. The bins
  stand at the kerb from 5:30 to 16:00 and trucks come from 6:30 to 14:00.
- `ow_built::kerb_bins` finds where the bins of a house stand: before its front door on a
  residential street, in the gap between two places where cars park, so that the arm can reach
  them whoever has parked there. Server and client work out the same places from the tile.
- A truck is a car in traffic (`Ride::GarbageTruck`) that keeps to streets with bins and stops
  at them the way a bus stops at bus stops, by the same code. Nobody can get on. Drivers behind
  it go round it as they do round a bus. Two trucks are at least 350 m apart when they come out.
- The arm is shown by three stand-ins: driving, reaching and tipping.
- The bins themselves are drawn by the client alone. The status of a player says which rounds
  have theirs out, as five bits. Whoever or whatever comes against a bin knocks it over, seen
  by each player for themselves, and the bin a truck has in its grip is not drawn at the kerb.
- Play messages go to version 61 for the stand-ins and the bits.

## Consequences

- `check_collection` watches a truck empty a street, measures how far the arm is from the bins,
  and sees that none comes on another day.
- Bins do not stop anybody, a bin that is knocked over is still lifted from where it stood, and
  emptied bins stand there until people take them in.
