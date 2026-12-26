# 0039: Machines are trees of parts, and the big wheel is the first

Status: accepted, 2026-12-25.

## Context

The plan calls for objects made of parts held together by connections, with
the Pacific Wheel on Santa Monica Pier as the showcase. The map has the wheel
as a building: a plain slab 3 m thick, 25 m long and 32 m high.

## Decision

- **A new core crate, `ow-assembly`**, after `ow-ocean` in the layers. It
  needs only `ow-math` and `ow-rules`.
- **An `Assembly` is a list of parts**, each on one before it, joined by a
  `Connection`: fixed, axle, hinge, slider or hanging. A machine is posed by
  a few numbers, one for each drive, so computers that share the numbers see
  the same machine.
- **`BigWheel` runs a wheel.** A motor turns it, and an operator eases it to a
  stop with the right car at the bottom when someone wants on or off.
- **The server says only how each wheel stands**: its angle, its rate and
  whether it has power, 9 bytes in each status. The client works out where
  every part is for the moment it is drawing. A rider's own wheel is drawn at
  the moment the rider is, so they stay in their car on a slow link.
- **The world's wheels are a list** (`PlacedWheel`) that the app gives to both
  server and viewer. Where a wheel stands, both leave out the smallest
  building the map has there, if it is under 400 square metres. The tiles
  stay true to their source, and buildings keep their numbers.

## Consequences

- The status format goes to version 15. A client and server of different
  versions refuse each other, as before.
- The wheel's legs and step are solid. Its cars are not, so a car can pass
  through someone who stands on the step.
- The cars do not swing.
- Taking things apart, and connections that fail, are still to come. They
  build on the same tree.
- A recording does not hold the wheels. Whoever plays one back gives the
  world's own.
