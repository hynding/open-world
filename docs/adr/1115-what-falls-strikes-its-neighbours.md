# 1115: What falls strikes the buildings beside it

Date: 2026-12-31. Status: accepted.

## Context

Large buildings fall whole or by wings (0930), and those beside them stood unharmed in the dust.

## Decision

- A large building, or a wing of one, that falls breaks wall sections of the buildings within a
  quarter of its height (`structure.strikes_share`), at most 30 m off: those that look its way,
  the nearest first, ten at most for each building.
- They are lost by the same way as any other section, so a neighbour that has lost too much falls
  in its turn, and strikes in its turn.

## Consequences

- A row of buildings can go down one after the other, but each only when its own walls say so.
- `structure.strikes_share` 0 has everything as it was.
- The heap itself lies where it did: it does not lean on the neighbour.
