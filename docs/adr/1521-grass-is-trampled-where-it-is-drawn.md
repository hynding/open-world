# 1521: Grass is trampled where it is drawn

Status: accepted
Date: 2027-01-01

## Context

Grass stood up again at once behind whoever went through it. Blades are drawn by each client alone,
round its camera, and are nothing to the server.

## Decision

Each client keeps what has been trodden for itself (`earth/trodden.rs`): a patch of 9.5 m holds how
far down the grass is in squares of 0.3 m, and which way it lies. It follows the figures of the
snapshot that go over the ground near the eye: people, animals, horses and the wheels of vehicles.
A single pass is gone within half an hour and a way many have gone within about two. Where grass
lies, blades are added that lie flat and show their lighter side, for otherwise a track would only
be seen from close by.

## Consequences

- No message and no save knows of it. Two players see the same track only if both were near when it
  was made, and it is gone after a restart.
- At most 320 patches are remembered, and one patch is drawn anew in a frame.
