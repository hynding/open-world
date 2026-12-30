# 0780: A line is shot between two far things and wound in

Status: accepted
Date: 2026-12-30

## Context

The feature list asks for tying objects together with a grapple and reeling them in (CHR-08). A
coil of rope ties two things, but whoever ties it has to stand by each of them, and it stays as
long as it was. The grappling line pulls only its owner.

## Decision

- The line launcher hooks one end where its owner looks with the first shot and the other end with
  the second: on the ground, a wall, a tree, a car, a kerb car or something loose. The push control
  has the winch take all of their lines in, or stops it, and stooping with the strike control lets
  them go.
- A line is a rope of the haulage step with an owner and a winch. What a taut one pulls with, and
  where a rope parts, is worked out in one place for both (`ow-character/src/line.rs`,
  `server/haul.rs`).
- The winch shortens the line while the pull is under what it can do (24 kN), so it stalls at what
  is too heavy or stuck. A line parts at 70 kN. A car that is wound in without a driver has its
  brakes let go, or nothing would move it on a road.
- One of the two has to be able to move. Hooking a parked car wakes it, and to whoever sees it that
  is taking a car.
- All limits are rules under `line`.

## Consequences

- No message changed: a line is drawn as a rope is, and the ring that shows where a throw lands
  shows where the hook goes.
- Boats and aircraft hold a line fast and do not feel it. People and animals cannot be hooked.
- Lines are not saved, and are gone with whoever shot them.
