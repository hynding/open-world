# 0245: A wingsuit has wings

Date: 2026-12-27. Status: accepted.

## Context

Somebody in a wingsuit looked the same as somebody falling, and a parachute was a flat board
on two poles.

## Decision

- `StandIn::Wingsuit` is a figure of its own. Other players have to see it, so play messages
  are version 56.
- The suit has wings from the arms to the knees and between the legs, and covers all of them.
- The canopy is nine cells bent along a circle, open in front, with eight lines to the
  shoulders. How high it is stays as it was.

## Consequences

- Clients and servers before this version cannot play with those after it.
