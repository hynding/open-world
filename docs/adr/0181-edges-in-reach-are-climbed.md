# 0181: Edges in reach are climbed

Date: 2026-12-26. Status: accepted.

## Context

The plan has the player vault and climb ledges from phase 3. Until now anything
taller than a step stopped them, so that a garden wall or a pier's edge could
only be passed by jetpack or grappling hook.

## Decision

- Climbing is a fifth way of moving in `ow-character`, beside walking, falling
  and swimming. It finds what can be climbed from the two questions a walk
  already asks of the world: what is in the way, and how high the ground is
  behind its face. Nothing on the map is marked, so walls, fences, crates, cars,
  low roofs and quays all can be.
- Jumping at something does it: a press on foot, or the key held in the air. An
  edge up to 2.3 metres over the feet is climbed and one up to 1.15 vaulted. Its
  top has to be level enough to stand on, with room for the body above it.
- Behind something thin, such as a fence, they come down on the other side.
- A swimmer with their head out gets up to a metre out of the water.
- Climbing takes stamina, and someone out of breath only vaults.
- Nobody climbs with their hands full, or while someone else stands in reach.
- The numbers are in the `character` rules.

## Consequences

- The client does not lead a climb: the player is drawn where the server has
  them, as in a fall.
- Townspeople and animals do not climb.
- Ladders and trees are not climbed yet, nor is anyone left hanging from an edge.
- There is a new activity and there are two new figures, in play messages 35.
