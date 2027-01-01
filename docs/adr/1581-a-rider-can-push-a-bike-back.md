# 1581: A rider can push a bike back

Date: 2027-01-01. Status: accepted.

## Context

A bike has no reverse gear. Whoever rode into a tree or a wall could only get off and leave it.

## Decision

- Holding S at a stand walks the bike back at 0.9 m/s, on a bicycle, a motorbike and a dirt bike.
  S still brakes first while the bike rolls ahead.
- It is part of the bike's own model, so the player's side and the server work out the same.

## Consequences

- No message changes: the key was sent before.
