# 0334: Rows of rings to swing along by hand

Date: 2026-12-30. Status: accepted.

## Context

The original Muscle Beach by the pier has ten rings on chains in a row, and people swing along
them from one to the next all day. The game had nothing to do with one's own arms but climbing.

## Decision

- `ow-games` has the swing: whoever hangs from a ring is a pendulum 3.1 m long, who kicks in time
  with it and takes the next ring near the end of a swing, when it is within arm's length. What
  they had of height and speed they keep. So the first ring takes a few swings and the others
  about one each. The rules are under `rings`; how the row is made is constants.
- A map says where rows stand. The frame is one entity and each ring one, so a ring that is let
  go swings on until it hangs still, and one at rest costs nothing on the network.
- A player takes hold with the use control, holds forward the way they look to go on, and lets go
  with the use control or a jump, flying on at the speed they had. Going along the whole row in
  one go is said, and counted.
- On most days somebody of the town swings from end to end, rests, and swings back. They wait on
  the ground while a player is on the row.

## Consequences

- A new activity and three new figures, within play messages 77.
- The rings do not tire anybody, and two players cannot pass each other on them.
