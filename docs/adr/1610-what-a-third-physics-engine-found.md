# 1610: What a third physics engine found

Status: accepted
Date: 2027-01-01

## Context

A third engine, Jolt, was put behind the physics port beside Rapier and Avian (decision 1410 of
open-world-earth). Those two work shapes out with the same library and agree on much that the
port never said. Jolt does not. 217 of the 223 checks of play passed on it as first written.

- Two failures were shots at windows. A pane lies in the plane of its wall, and whether the shot
  met the glass or the wall first was up to the last digits. On Rapier a shot at the middle of a
  window could bounce off it, and the next go through.
- One was a fence. Whoever climbs looks for its top 5 cm behind its face, and a fence of boards is
  5 cm thick.
- One was two people walking into each other head on. An exact engine lets them stand nose to nose
  while they part by thousandths of a millimetre a frame, which the check took for a jerky walk.
- Two were questions the port had left open: what a sweep that starts across a wall finds, and how
  deep a loose thing may stay in someone.

## Decision

- **The port says what its first two adapters did**, and `ow-conformance` checks it on each:
  - two surfaces meet halfway between their frictions and between their bounces
    (`Surfaces::between`);
  - a mesh carries on its front, and rays and sweeps meet it from both sides;
  - a sweep that starts touching something is stopped only if it goes further in;
  - contacts are told once for each pair of colliders, and not again because a body slept;
  - a body that nothing moves pushes a loose one out to within a centimetre;
  - a mesh is for bodies that forces do not move, and gravity is as it was set.
- **The glass of a window is met a millimetre before its wall.**
- **The top of something is looked for from 4.5 cm behind its face**, so a fence of boards has one.
- **The check of poor lines passes over a walk of less than a millimetre a frame**, which is its
  own measure of standing still.

No method or type of the port changed, and no message, save, recording or tile.

## Consequences

- Play is as it was on Rapier and Avian but for this: a shot that meets a window breaks it the
  first time, where before some bounced off.
- An adapter that parts from any of this fails its conformance checks, which take a second,
  instead of some check of play.
