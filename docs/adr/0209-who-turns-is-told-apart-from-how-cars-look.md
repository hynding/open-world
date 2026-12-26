# 0209: Who signals a turn is told in the player's status

Date: 2026-12-26. Status: accepted.

## Context

Headlights and brake lights follow from how a vehicle has moved (0202). A turn signal comes
before the turn, so only the driver on the server knows of it.

## Decision

- A car in traffic signals from 30 metres before the end of its lane until it has come
  round the corner, on the side it turns to.
- Each player's status lists the cars within 120 metres that do, at most sixteen, each by
  its number and side. The look of a car is not touched: changing it would send the whole
  of it again.
- The client blinks the lamps, each car in its own time.

## Consequences

- Play messages are at version 46.
- Vehicles that players drive do not signal, nor does a car that pulls out round
  something. Police cars, ambulances and fire engines on a call do as other traffic does.
