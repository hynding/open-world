# 1250: Awnings and balconies are kept by the dozen, with a ball round each dozen

Status: accepted
Date: 2026-12-31

## Context

The camera, the map, the names over people's heads and the sounds of a street all ask whether a
wall or an awning lies between two places, several times in a frame. Walls were already ruled out by
how far off they are. Awnings were not: each one of a tile was measured against each line. When
every flat got a balcony, which counts as an awning here, a tile of the town came to hold thousands
of them. In flight that was a third of all the work of the desktop game, and up to 8 ms of each
frame in a browser.

## Decision

- `ow_built::Awnings` holds the awnings and balconies of a tile. It sorts them by where they are,
  keeps them in bunches of twelve, and knows a ball round each bunch and one round them all.
- `Awnings::met` passes over a whole bunch when the line does not come into its ball. It measures
  the rest exactly as before.

## Consequences

- What is met is the same as before: the ball only rules out what cannot be met.
- Whoever adds something else there may be thousands of in a tile, and that is asked about in every
  frame, should put it in bunches too.
