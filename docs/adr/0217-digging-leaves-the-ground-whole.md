# 0217: Digging leaves the ground whole

Date: 2026-12-26. Status: accepted.

## Context

The plan asks for limited digging in sand and soil. The ground is a fixed surface of
heights in tiles that every player and server shares, whose samples are metres apart. A
hole somebody could lie in is smaller than one step of it, and record 0169 already has a
landslide lie on the ground and not change it.

## Decision

- A spade, from a hardware shop, is held in the hand. On sand or earth R digs with it and
  does not swing it. Roads, floors, decks and the sea bed are not dug.
- What is dug is a hole and a heap beside it, both figures on the ground. A hole is a
  shallow rim with a dark middle; the heap has the size that much loose sand takes at the
  slope it keeps. Each spadeful makes both larger, up to `dig.most_l`.
- One spadeful in thirty or so has something in it: mostly coins or a shell. What it is
  comes from the session's own numbers, and it is worth about a dollar and a half on the
  whole: a pastime, not a living.
- The sea fills a hole that it reaches. The others go twenty minutes after everybody has
  left, and there are at most forty.

## Consequences

- Nobody falls into a hole, and a heap is walked through. Both are lower than a step.
- Nothing is added to saves or to handovers: holes are of the session.
- A hole is a new figure, so it comes with play messages version 48.
- `check_dig` plays it on every physics engine.
