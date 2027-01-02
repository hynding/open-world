# 0131: What someone holds is placed by whoever draws it

Date: 2026-12-25. Status: accepted.

## Context

A bat has to move with the arm. Sending its place each tick would cost as much
as sending another person, and it would trail behind the hand, because a client
draws its own player ahead of what the server last said.

## Decision

- The server says who has a thing and where on them it is: in the hand, on the
  head, on the legs or round all of them (`Appearance::Carried`).
- The client puts it on the figure as that figure is drawn in the same frame.
  It is not drawn while its holder is not drawn standing.
- A torch gives a cone of light from there. At most six are lit at once.

## Consequences

- What is held costs no bandwidth while nothing about it changes.
- It vanishes while someone lies limp, drives or flies.
- Neighbouring servers do not show what people over the edge hold.
