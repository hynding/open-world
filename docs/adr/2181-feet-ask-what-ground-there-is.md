# 2181: Feet ask what ground there is

Status: accepted, 2027-01-02

## Context

A foot that is put down ahead has to be as high as the ground is there. Only the place under
the body is told. Asking the physics engine would cost a ray for each step of each person, and
the page that shows the game has no engine when it plays on a server.

## Decision

Feet ask only when a foot goes to a new place, and only for people and animals who are near
enough to be drawn limb by limb. The viewer answers from what it draws: the slope of the land
and of laid streets, steps out of doors and flat tops (`earth/standing.rs`, `under_feet`). It
answers only if the body itself stands on that ground. Where it knows nothing, feet go on as
the way went up or down so far.

## Consequences

- Inside buildings and on vehicles feet are level with the body, which goes up stairs there
  as the way did so far.
- A new kind of ground that people walk on is added to `under_feet`.
- Toes keep out of the next step of a stair: the foot is put back a little.
