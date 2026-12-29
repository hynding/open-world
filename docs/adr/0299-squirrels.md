# 0299: Squirrels keep to a tree, hide behind its trunk, and are drawn by each client alone

Date: 2026-12-29. Status: accepted.

## Context

The list of wild animals has squirrels, which are seen by day under the street trees of the city.
They matter to no rule, and each is less than half a metre long.

## Decision

- As with the pigeons (0296) a squirrel is where its tree and the clock have it. About one tree
  with a crown in seven has one, chosen by lot from where the tree stands. Nothing is sent.
- It goes in bounds from one nut to the next on one side of its tree, and sits up to eat some.
- One that somebody comes at runs to the trunk, up it, and round to the side where it is not
  seen. It waits there 9 to 20 s and climbs down head first.
- A trunk is narrower the higher it is, so `ow_built::trunk_tapers` says by how much.
- They are in by night, in rain and in a strong wind.

## Consequences

- Two players may see the same squirrel in different places, since each client frightens its own.
- They are drawn in play only, within 60 m, ten at most, as one mesh built anew each frame.
