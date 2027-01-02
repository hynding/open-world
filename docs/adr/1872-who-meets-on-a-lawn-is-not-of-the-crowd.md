# 1872: Who meets on a lawn is not one of the crowd

Status: accepted
Date: 2027-01-02

## Context

People should do yoga and exercise in the parks, all at once and facing one who leads, and a player
should be able to join in.

## Decision

- Lawns with room between the trees, paths and houses follow from the tile (`ow_built::lawns`).
- A meeting is set up by the server near players, like the people at a playground. What is done when
  follows from the clock (`ExerciseRules::move_at`), so that all who take part agree.
- Positions are kinds of figure. Those that are movements are animated by the client.
- A player on a free mat is `AtPlay` there: they do as the one who leads does, and after a minute it
  has done them good.

## Consequences

- They do not run from trouble, as townspeople do.
- A server and a client need no tiles made again.
