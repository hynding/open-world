# 0211: A skateboard that is ridden stays in the bag

Date: 2026-12-26. Status: accepted.

## Context

Scooters, bicycles and motorcycles are vehicles that stand in the world and are saved and
handed over. A skateboard is something a person carries, and a second kind of thing that
is now in the bag and now in the street would have to be kept whole through saves,
handovers, falls and players who leave.

## Decision

- A skateboard is an item from a sports shop. Using it from the bag puts a board under the
  feet that moves as a bicycle does by its own rules (`skateboard.*`).
- The item never leaves the bag. The board in the world is there only while somebody who
  has the item rides it, and is taken away in the tick after.

## Consequences

- Nothing is added to saves or to handovers. Whoever crosses between servers on a board
  arrives on foot with it in the bag.
- There are no jumps or tricks, and the pushing foot is not shown.
