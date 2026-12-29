# 0314: Window cleaners on tall buildings

Status: accepted

## Context

The walls of tall buildings were the part of the city where nothing ever happened.

## Decision

On working days two people hang on a platform before a wall of some tall building and clean its
windows, a storey at a time, down and up again.

`ow_built::tall_walls` finds the walls: of each building at least 24 m high with a flat roof and
a front of glass or brick, the longest wall with nothing close before it. Fronts of stucco may
have balconies and are left out. The region has about 200 such buildings, and a quarter of them,
drawn anew each day, have somebody at work.

How high a platform is follows from the time and the number of the building, so that a server
that starts later has it in the same place. Ropes and platform are two stand-ins, for only the
platform moves. Its floor is solid and carries whoever lands on it.

## Consequences

- Rules `street.cleaners_*` say when they work, where, and how fast.
- They come and go only when nobody is within 300 m, and stop where a wall is damaged.
- They cannot be spoken to, and nothing happens to them: they are not people of the street.
