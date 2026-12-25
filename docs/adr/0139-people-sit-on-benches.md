# 0139: Players sit down on benches

Date: 2026-12-25. Status: accepted.

## Context

Benches stand along the streets and were only something to walk round.

## Decision

- E by a bench sits down on it, two to a bench. Any move gets up again, and so
  does the bench being knocked over.
- Sitting brings breath back faster, wins back some health and eases what aches,
  by `rest` rules.
- A figure that sits is added to the figures a snapshot may hold, so the play
  messages are version 24.

## Consequences

- People on the street do not sit down yet.
