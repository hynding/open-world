# 0992: No garage over a front door

Date: 2026-12-31. Status: accepted.

## Context

A house whose front wall looks on both a street and an alley had its garage door painted across
its front door, and the garage stood in the way of whoever was let in.

## Decision

`ow_built::entrance` drops the garage towards the alley when its wall is the wall of the front
door. The garage then goes beside the door if there is room, or is left out.

## Consequences

Some houses lose their garage. How many is not counted. Tiles are not affected: doors are worked
out when a tile is read.
