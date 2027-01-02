# 1692: Faults of a quarter are kept with the world

Status: accepted
Date: 2027-01-01

## Context

A world goes on after its server was stopped. A quarter that was dark should be dark still, and what is
broken there is already in the save as damage.

## Decision

- A save holds each fault: its quarter, what failed, why, where it is to be mended, how long is left,
  and how long the quarter has been dark. The save format has one more number for it. Saves from
  before read as if nothing had failed.
- What lies broken in a tile that comes into reach with no fault kept is put up again without a word:
  its crew has long been there.

## Consequences

- Who was at work, and a crew on its way, are not kept. A crew sets out again.
