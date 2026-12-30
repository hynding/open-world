# 0660: What seldom changes is worked out once, or in turns

Status: accepted
Date: 2026-12-30

## Context

On foot in a street, nothing new comes into view for most frames. Still each frame laid out the
routes of all ships from their places on the globe, asked each building layer whether there was
anything to do, worked out the same ten thousand corners of soft shade, sewed all flags anew and
looked through every road of every tile for the height of the ground. A browser has one thread for
all of this, so it was felt there most.

## Decision

- Ship routes are laid out once (`SeaWays`). Only routes with a boat near enough for somebody to
  see or to stand on are asked where their boats are.
- A road says once how far it reaches. Whoever asks what road lies under a point looks closely at
  those that reach it.
- The corners of the shade under feet are kept in a table. Feet more than 18 m off get half of them.
- Flags are sewn anew every 0.03 s, every 0.08 s if none is nearer than 90 m, and at once when the
  eye has moved 4 m.
- Once the ground and its plants are there, the five layers that lie on it (docks, burials, drives,
  skirting, lawns) look for work one frame each, in turn.

## Consequences

- A layer notices a new tile up to five frames later. None of them is what anybody waits for.
- New code that goes through all of something each frame should first ask whether it can have
  changed.
