# 0318: Drivers get out on the side that has room

Status: accepted
Date: 2026-12-29

## Context

A driver always got out on the left. Where a car in traffic, a wall or a parked car stood there, they
stood in it. Since cars in traffic push people aside who are in them, somebody who got out between
two cars could not get away.

## Decision

- Before a driver gets out, the shape of somebody standing is moved from the middle of the car to
  where they would stand. When something is in its way on the left and nothing on the right, they get
  out on the right. With both sides taken it is the left, as before.
- Trams push people aside as cars in traffic do.

## Consequences

- An engine that cannot sweep shapes has everybody get out on the left.
- `check_round` stops a car in a queue of others and has its driver walk off; it runs on both
  engines.
