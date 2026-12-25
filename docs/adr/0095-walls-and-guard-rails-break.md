# 0095: Garden walls and guard rails break when hit hard enough

Date: 2026-12-25. Status: accepted.

## Context

A car went through a fence or a hedge, and stopped dead at a garden wall or a
guard rail whatever its speed.

## Decision

- Walls and guard rails stand panel by panel, as fences and hedges do. A panel
  of wall is up to 2.4 metres long and one of rail up to 3.8, post to post.
- What counts against a panel is the car's speed straight at it. A car that
  slides along a wall or a rail does it no harm.
- A car straight at a garden wall goes through from about 12 m/s, and at a
  guard rail from about 25. A slower blow is remembered, and the next adds to
  it.
- A wall comes down as masonry in two rows, a rail as bent steel off the top
  of its posts.
- Their numbers are apart from those of fences, so a saved game's fences stay
  as they were.
- A wall that holds up the ground behind it does not break.

## Consequences

- Bolt cutters cut only fences, and only fences are put back by hand.
- A wall that is hit but stands looks no different.
