# 0320: The trunks of trees are climbed as ladders are

Status: accepted
Date: 2026-12-29

## Context

Players climb edges (0181) and the ladders of piers. The feature list also asks for trees, and a
trunk only stood in the way.

## Decision

- The bare trunk of a tree near a player is a ladder to the character: `Ladder::is_trunk`. It has
  no side of its own; whoever climbs it is on the side they came from.
- It is taken only by somebody who goes at it with the jump control held, so nobody climbs a street
  tree they walk into. Forward and back go up and down, and the jump control lets go, as on a
  ladder.
- It goes as far as the trunk is bare: to the fronds of a palm, and to the first branches of
  another tree. There is nothing to step on to there. A tree with less than 2.8 m of bare trunk is
  not climbed.
- Whoever falls from one is hurt as from any height.

## Consequences

- No message changes: the figure on a trunk is the figure on a ladder.
- Trunks are those the server keeps to be run into, so a felled tree is not climbed.
- `check_ladder` has a palm climbed on both engines.
