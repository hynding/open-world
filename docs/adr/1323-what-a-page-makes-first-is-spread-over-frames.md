# 1323: What a page makes first is spread over frames

Status: accepted
Date: 2027-01-01

## Context

Some things are made once, when they are first needed, and all in the same frame: what people are
made of, the three large pictures of walls, and the picture of high thin cloud.

## Decision

- What most people are made of is made a part at a time in a page too, before the ground is.
- The renderer is given one picture of walls in a frame, before the first tile with buildings.
- The picture of high cloud is an errand like the other pictures, and the clouds come with it.
- A landmark that stands nowhere near a tile's houses is passed over when room is made for it.

## Consequences

- Where jobs run within the frame, as in most tests, nothing has changed.
